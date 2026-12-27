"""The vocalist: `source/singer.png` cut into layers. All coordinates are pixels of that painting."""
from functools import lru_cache
from pathlib import Path

import cv2
import numpy as np

from cut import Cut, area, disc, load, over, paint_line, patch, spread, strip, stroke, take, underpaint

BONES = [
    # name, parent, joint, tip
    ("root", None, (316, 672), (316, 640)), ("spine", "root", (314, 630), (314, 580)), ("chest", "spine", (314, 566), (314, 400)),
    ("neck", "chest", (326, 380), (326, 340)), ("head", "neck", (334, 326), (312, 186)),
    ("jaw", "head", (338, 292), (284, 346)), ("face", "head", (284, 280), (262, 280)),
    ("mshut", "face", (284, 312), (284, 322)), ("eshut", "face", (283, 262), (283, 272)), ("brow", "face", (284, 252), (284, 242)),
    ("uaR", "chest", (441, 418), (507, 512)), ("faR", "uaR", (507, 512), (624, 493)),
    ("h_open", "faR", (624, 493), (700, 470)), ("h_horns", "faR", (624, 493), (700, 470)), ("h_fist", "faR", (624, 493), (690, 480)),
    ("uaL", "chest", (232, 424), (157, 520)), ("faL", "uaL", (157, 520), (168, 408)), ("haL", "faL", (168, 408), (196, 350)),
    ("thL", "root", (262, 690), (168, 890)), ("shL", "thL", (168, 890), (146, 1126)), ("ftL", "shL", (146, 1126), (96, 1216)),
    ("thR", "root", (384, 690), (496, 890)), ("shR", "thR", (496, 890), (492, 1126)), ("ftR", "shR", (492, 1126), (536, 1204)),
    ("vestL", "chest", (240, 392), (232, 610)), ("vestR", "chest", (404, 392), (408, 620)),
    ("strapL", "vestL", (209, 582), (194, 668)), ("strapR", "vestR", (424, 602), (448, 672)), ("chain", "root", (372, 668), (420, 772)),
]

ARM_R = [(441, 385, 0), (452, 390), (461, 400), (468, 412), (474, 427), (479, 440), (488, 450), (498, 460), (513, 461), (513, 478), (526, 489), (545, 485), (572, 485), (588, 473), (612, 467), (626, 470, 0),
         (640, 514, 0), (622, 523), (600, 531), (580, 531), (556, 537), (514, 542), (480, 519), (461, 504), (440, 482), (430, 466), (426, 445), (430, 415)]
HAND_R = [(619, 466, 0), (637, 444), (641, 420), (650, 413), (661, 424), (660, 446), (700, 416), (718, 418), (716, 430), (735, 440), (736, 452), (738, 462), (736, 474),
          (724, 494), (722, 506), (690, 508), (640, 514, 0), (634, 517, 0), (623, 492, 0)]
ARM_L = [(219, 390, 0), (212, 397), (202, 416), (196, 434), (186, 452), (179, 470), (178, 500), (176, 522), (160, 540), (150, 555, 0), (166, 552), (190, 537), (212, 505), (218, 490, 0)]
FORE_L = [(148, 404, 0), (144, 412), (140, 414), (146, 424), (143, 434), (132, 441), (138, 452), (136, 462), (142, 470), (134, 488), (130, 508), (133, 530), (138, 545), (149, 552),
          (160, 551), (174, 543), (183, 523), (184, 500), (181, 470), (185, 466), (186, 458), (191, 452), (186, 445), (188, 434), (194, 422), (192, 408), (192, 402, 0)]
MIC_L = [(104, 398), (116, 384), (142, 371), (149, 352), (158, 340), (178, 330), (198, 322), (208, 330), (216, 330), (222, 318), (236, 312), (249, 314), (256, 324), (257, 334), (254, 346), (245, 355),
         (222, 357), (223, 368), (213, 386), (196, 402), (194, 412, 0), (148, 414, 0), (151, 398), (150, 385), (126, 398), (110, 404)]
HEAD = [(262, 201), (274, 196), (296, 186), (320, 182), (341, 183), (356, 189), (364, 200), (370, 216), (377, 236), (380, 262), (377, 288), (368, 301), (356, 304), (344, 306), (338, 314),
        (325, 331), (308, 344), (293, 350), (281, 345), (273, 332), (266, 316), (259, 300), (256, 284), (257, 268), (254, 255), (247, 246), (245, 226), (250, 211)]
NECK = [(290, 330, 0), (298, 352), (294, 372, 0), (304, 376), (320, 376), (344, 369), (363, 352), (360, 338), (354, 326), (356, 300, 0), (330, 290, 0)]
TOP = [(262, 384, 0), (300, 346, 0), (356, 330, 0), (374, 384, 0), (374, 520), (366, 575), (372, 620), (376, 660, 0), (240, 660, 0), (246, 618), (254, 594), (250, 560), (250, 520), (258, 470), (266, 430)]
VEST_L = [(262, 369), (283, 353), (299, 347, 0), (295, 357), (289, 373), (285, 396), (280, 418), (272, 440), (263, 462), (259, 490), (255, 520), (254, 560), (255, 588), (251, 599), (240, 602), (238, 624, 0),
          (226, 622), (214, 610), (206, 600), (204, 584), (211, 566), (217, 540), (217, 500), (221, 460), (222, 420), (220, 392), (220, 378), (226, 366), (243, 364), (253, 361)]
VEST_R = [(355, 344), (357, 333), (364, 338), (374, 345), (386, 353), (394, 362, 0), (401, 366, 0), (405, 361, 0), (409, 367, 0), (415, 369, 0), (419, 363, 0), (423, 368, 0), (428, 371, 0), (432, 366, 0), (436, 372, 0), (445, 377), (449, 383), (446, 388), (438, 391), (430, 412), (426, 440), (429, 464), (440, 482), (442, 510), (437, 530), (440, 552),
          (446, 568), (457, 574), (464, 600), (452, 614), (438, 620), (418, 630), (400, 634), (384, 640), (372, 638), (366, 612), (360, 586), (355, 560), (353, 534), (358, 510), (358, 480), (358, 456), (366, 430), (366, 400), (366, 376), (364, 356)]
STRAP_L = [(202, 571), (214, 574), (222, 598), (214, 624), (206, 655), (193, 675), (183, 662), (188, 636), (199, 611), (199, 594)]
STRAP_R = [(416, 590), (426, 598), (438, 622), (450, 642), (464, 654), (465, 664), (445, 682), (430, 674), (428, 654), (418, 632), (411, 606)]
CHAIN = [(364, 664), (378, 662), (386, 682), (398, 706), (420, 730), (438, 728), (444, 700), (440, 684), (450, 686), (464, 706), (466, 740), (456, 772), (436, 784), (410, 780), (390, 756), (376, 720), (368, 690)]
PANTS = [(224, 634), (232, 616), (244, 615, 0), (262, 627), (300, 634), (342, 634), (372, 626), (400, 634), (424, 624), (438, 646), (442, 664), (450, 690), (468, 720), (482, 760), (500, 776), (506, 800), (516, 840), (526, 862),
         (540, 870), (546, 914), (534, 930), (538, 990), (538, 1030), (548, 1070), (544, 1104), (540, 1130), (566, 1152), (604, 1172), (606, 1204), (570, 1216), (500, 1204), (440, 1192), (440, 1150), (446, 1110), (440, 1010), (440, 900), (424, 862), (396, 842),
         (360, 790), (324, 750), (300, 768), (262, 826), (214, 890), (212, 930), (212, 980), (204, 1030), (188, 1110), (194, 1200), (160, 1212), (110, 1232), (28, 1216), (30, 1184), (60, 1160), (96, 1120), (92, 1090), (96, 1050), (108, 1010), (114, 920), (118, 880),
         (140, 820), (164, 756), (200, 680)]
CABLE = [(519, 846, 0), (560, 858), (584, 890), (568, 920), (620, 930), (626, 1000), (700, 1080), (756, 1150), (756, 1180), (690, 1100), (604, 1000), (600, 946), (550, 940), (562, 890), (528, 864, 0)]
# Locks of hair, root first: name, group, width, points. "back" flies behind the body, "front" falls
# over the face.
LOCKS = [
    ("p0", "back", 24, [(352, 186), (372, 166), (404, 160), (434, 180), (458, 208), (484, 224), (512, 224), (529, 211)]),
    ("p1", "back", 34, [(356, 190), (388, 172), (424, 184), (456, 220), (484, 254), (518, 270), (544, 264), (558, 249)]),
    ("p2", "back", 36, [(358, 194), (396, 186), (436, 214), (466, 256), (500, 280), (536, 292), (560, 322), (568, 356)]),
    ("p3", "back", 38, [(360, 198), (402, 204), (440, 246), (470, 292), (502, 312), (524, 334), (534, 356), (530, 376)]),
    ("p4", "back", 38, [(360, 202), (400, 220), (432, 268), (462, 318), (492, 346), (514, 376), (540, 396), (564, 396)]),
    ("p5", "back", 38, [(362, 206), (396, 238), (424, 290), (452, 340), (480, 376), (498, 408), (522, 428), (536, 420)]),
    ("p6", "back", 38, [(362, 210), (388, 252), (412, 308), (438, 358), (466, 396), (488, 424), (516, 442), (548, 432)]),
    ("p7", "back", 34, [(364, 214), (380, 262), (400, 318), (424, 366), (452, 402), (470, 424), (492, 440), (512, 456)]),
    ("p8", "back", 28, [(366, 220), (374, 266), (388, 312), (402, 350), (424, 380), (444, 400), (460, 414)]),
    ("p9", "back", 22, [(368, 226), (370, 262), (374, 296), (380, 324), (388, 348), (398, 366)]),
    ("p10", "back", 20, [(346, 190), (346, 172), (358, 156), (380, 152), (404, 158), (430, 172), (452, 194), (463, 214)]),
    ("f0", "front", 16, [(258, 206), (243, 228), (231, 256), (223, 282), (225, 302), (232, 316)]),
    ("f1", "front", 30, [(262, 206), (250, 232), (243, 262), (243, 292), (249, 322), (257, 348), (256, 368)]),
    ("f2", "front", 15, [(260, 214), (254, 242), (252, 272), (256, 302), (262, 328), (268, 354)]),
    ("f3", "front", 24, [(306, 226), (322, 254), (334, 284), (341, 312), (344, 340), (350, 380)]),
    ("f4", "front", 12, [(322, 236), (331, 266), (330, 288), (337, 312), (343, 336)]),
    ("f5", "front", 18, [(366, 282), (364, 302), (367, 320), (373, 336), (376, 350)]),
]


@lru_cache
def paint():
    return load(Path(__file__).parent / "source" / "singer.png")


def bright(img, lo, hi):
    v = img[..., :3].max(-1)
    return np.clip((v - lo) / (hi - lo), 0, 1)


def union(*m):
    return np.clip(np.max(m, axis=0), 0, 1)


def arm_right(src):
    s = src.shape
    seen = area(s, ARM_R)
    # The shoulder goes on under the vest, the wrist under the glove.
    skin = area(s, [(441, 388), (470, 420), (474, 446), (458, 480), (440, 478), (430, 450), (432, 410)])
    a = underpaint(src, seen, union(disc(s, 438, 419, 34) * (1 - seen)), known=skin * seen, ink=3.0)
    cuff = area(s, [(600, 474), (622, 474), (634, 512), (612, 520)])
    return over(a, underpaint(src, seen * 0, area(s, [(618, 474, 0), (636, 474, 0), (650, 510, 0), (632, 514, 0)]), known=cuff, dark=0.45, ink=2.0))


def hands(src):
    s = src.shape
    glove = area(s, [(632, 470), (660, 460), (684, 470), (680, 500), (642, 500)])
    seen = area(s, HAND_R)
    openh = underpaint(src, seen, seen * 0, known=glove, dark=0.3, ink=2.0)
    grip = take(src, area(s, MIC_L))
    # The fist is the hand on the microphone without the microphone.
    fist = [(152, 356), (160, 342), (180, 332), (198, 325), (206, 334), (210, 346), (220, 354), (221, 368), (211, 384), (195, 401), (192, 414, 0), (152, 416, 0), (152, 398), (150, 378)]
    body = area(s, [(140, 366, 0), (166, 352, 0), (176, 372, 0), (150, 392, 0)]) + area(s, [(206, 328, 0), (222, 320, 0), (224, 350, 0), (208, 350, 0)])
    leather = area(s, [(156, 384), (190, 384), (186, 404), (156, 402)])
    ball = underpaint(patch(src, np.clip(body, 0, 1) * area(s, fist), 7), area(s, fist) * (1 - np.clip(body, 0, 1)), area(s, fist), known=leather, ink=2.2)

    def place(img, wrist, turn, scale, flip, to=(624, 493)):
        c, z = np.cos(turn) * scale, np.sin(turn) * scale
        m = np.array([[c * flip, -z, 0], [z * flip, c, 0]], np.float32)
        m[:, 2] = np.array(to) - m[:, :2] @ np.array(wrist, np.float32)
        return cv2.warpAffine(img, m, (s[1], s[0]), flags=cv2.INTER_CUBIC, borderMode=cv2.BORDER_CONSTANT).clip(0, 1)
    fist_r = place(ball, (172, 410), 1.36, 1.02, 1)
    # Horns: the palm, forefinger and little finger of the open hand with the curled middle fingers.
    gone = [(690, 456), (700, 444), (735, 436), (740, 450), (738, 484), (700, 490), (686, 478)]
    thumb = [(634, 446), (640, 412), (660, 410), (664, 448), (650, 452)]
    palm = [(626, 474), (640, 452), (660, 454), (680, 452), (699, 447), (702, 464), (699, 488), (686, 502), (644, 510), (630, 508)]
    keep = area(s, HAND_R) * (1 - area(s, gone)) * (1 - area(s, thumb))
    base = underpaint(src, keep, area(s, palm), known=glove, ink=2.4)
    curled = take(src, area(s, [(164, 356), (178, 341), (197, 333), (207, 342), (207, 362), (196, 376), (182, 380), (168, 374)]))
    base = over(place(curled, (186, 356), 1.50, 0.98, 1, to=(690, 470)), base)
    lock = take(src, area(s, [(200, 352), (206, 344), (222, 354), (221, 368), (210, 374), (202, 366)]))
    base = over(place(lock, (212, 360), 2.5, 1.15, 1, to=(668, 455)), base)
    return openh, base, fist_r, grip


def arm_left(src):
    s = src.shape
    up, fore = area(s, ARM_L), area(s, FORE_L)
    skin = area(s, [(204, 420), (218, 404), (218, 484), (190, 526), (186, 480)])
    upper = underpaint(src, up, union(disc(s, 236, 424, 33), disc(s, 157, 518, 25)) * (1 - up), known=skin, ink=3.0)
    leather = area(s, [(156, 412), (186, 412), (184, 428), (156, 428)])
    lower = underpaint(src, fore, area(s, [(152, 388, 0), (190, 388, 0), (192, 410, 0), (149, 410, 0)]) * (1 - fore), known=leather, dark=0.3)
    return upper, lower


def head(src):
    s = src.shape
    base = take(src, area(s, HEAD))
    img = src
    # Closed mouth: upper and lower lip brought together. The gap between them is what the jaw closes.
    lips = area(s, [(268, 304), (278, 299), (292, 301), (301, 312), (299, 326), (290, 335), (278, 334), (271, 322)])
    skin = area(s, HEAD) * (1 - lips) * area(s, [(262, 292), (300, 292), (316, 316), (300, 340), (280, 342), (268, 320)])
    shut = np.dstack([spread(img, cv2.erode((skin > 0.98).astype(np.uint8), np.ones((3, 3), np.uint8)).astype(np.float32)), np.ones(s[:2], np.float32)])
    upper = area(s, [(269, 304), (278, 299), (288, 301), (300, 310), (297, 312), (286, 305), (277, 305)], 0.5)
    lower = area(s, [(274, 326), (282, 330), (292, 326), (299, 318), (299, 326), (291, 335), (279, 335)], 0.5)
    lift = np.float32([[1, 0, 0], [0, 1, -17]])
    low = cv2.warpAffine(take(img, lower), lift, (s[1], s[0]), flags=cv2.INTER_CUBIC)
    mouth = take(shut, area(s, [(264, 300), (278, 294), (296, 296), (306, 310), (298, 322), (284, 326), (270, 318)], 2.2))
    mouth = over(low, mouth)
    mouth = over(take(img, upper), mouth)
    mouth = over(paint_line(stroke(s, [(269, 305), (279, 308), (289, 309), (301, 311)], 2.0), (0.16, 0.05, 0.05)), mouth)

    # Closed eyes: lids in the colour of the make-up with a thick lash line.
    eyes = np.zeros(s, np.float32)
    for lid, lash in (([(254, 268), (260, 262), (268, 263), (272, 268), (268, 275), (260, 275)], [(255, 269), (261, 273), (267, 273), (272, 269)]),
                      ([(290, 263), (297, 257), (308, 256), (317, 260), (308, 269), (297, 270)], [(289, 264), (296, 269), (306, 269), (318, 260)])):
        m = area(s, lid, 0.7)
        around = np.clip(cv2.dilate(m, np.ones((9, 9))) - cv2.dilate(m, np.ones((3, 3))), 0, 1)
        warm = np.array([0.62, 0.40, 0.33], np.float32)
        tone = spread(img, (around > 0.9).astype(np.float32)) * 0.45 + warm * 0.55
        col = np.dstack([tone * m[..., None], m])
        crease = stroke(s, [(x, y - 7) for x, y in lash], 1.2) * 0.6
        eyes = over(paint_line(crease, (0.22, 0.10, 0.09)), over(col, eyes))
        eyes = over(paint_line(stroke(s, lash, 3.0), (0.05, 0.03, 0.04)), eyes)

    # Brows on their own layer, with skin where they used to be.
    where = area(s, [(253, 254), (262, 254), (274, 260), (272, 266), (258, 262)], 0.4) + area(s, [(277, 257), (290, 254), (301, 247), (309, 247), (308, 253), (300, 256), (288, 262), (279, 262)], 0.4)
    dark = 1 - bright(img, 0.30, 0.55)
    brow = np.clip(where, 0, 1) * dark
    base = patch(base, cv2.dilate(brow, np.ones((3, 3))) * np.clip(where, 0, 1), 3)
    return base, mouth, eyes, take(src, brow)


def head_weights(p):
    """Features drift with the face, the mouth closes with the jaw."""
    x, y = p[:, 0], p[:, 1]
    step = lambda a, b, v: (lambda t: t * t * (3 - 2 * t))(np.clip((v - a) / (b - a), 0, 1))
    jaw = step(308, 328, y) * np.clip(step(336, 304, x), 0, 1)
    face = np.exp(-(((x - 284) / 34) ** 2 + ((y - 282) / 46) ** 2)) * step(222, 246, y)
    face = np.clip(face * 1.25, 0, 1) * (1 - jaw)
    return {"jaw": jaw, "face": face, "head": 1 - jaw - face}


def pants_weights(p):
    x, y = p[:, 0], p[:, 1]
    step = lambda a, b, v: (lambda t: t * t * (3 - 2 * t))(np.clip((v - a) / (b - a), 0, 1))
    out = {}
    right = step(300, 346, x)
    hip = step(672, 760, y + 0.10 * np.abs(x - 322))
    out["root"] = 1 - hip
    for s, w, knee, ankle in (("L", 1 - right, (168, 890), (146, 1118)), ("R", right, (496, 890), (492, 1118))):
        k, a = step(knee[1] - 34, knee[1] + 34, y), step(ankle[1] - 18, ankle[1] + 18, y)
        out["th" + s], out["sh" + s], out["ft" + s] = hip * w * (1 - k), hip * w * k * (1 - a), hip * w * k * a
    return out


def layers(k=1.0):
    src = paint()
    s = src.shape
    openh, horns, fist, grip = hands(src)
    upper, fore = arm_left(src)
    base, mouth, eyes, brow = head(src)
    neck = area(s, NECK)
    bare = area(s, [(302, 336), (330, 326), (334, 342), (320, 352), (304, 350)])
    strands = cv2.dilate((1 - bright(src, 0.45, 0.62)) * area(s, [(332, 300), (362, 300), (362, 334), (344, 346), (334, 349)]), np.ones((5, 5)))
    throat = underpaint(patch(src, strands, 6), neck * area(s, [(280, 330, 0), (322, 334, 0), (342, 306, 0), (366, 306, 0), (366, 384, 0), (280, 384, 0)]), neck, known=bare, dark=0.10, ink=2.0)
    vl, vr = area(s, VEST_L), area(s, VEST_R)
    top_seen = area(s, TOP) * (1 - np.clip(vl + vr, 0, 1)) * (1 - area(s, NECK) * area(s, [(280, 280, 0), (370, 280, 0), (370, 374, 0), (280, 374, 0)]))
    belt = area(s, PANTS)
    wide = area(s, [(236, 392), (262, 372), (300, 352), (352, 340), (384, 372), (400, 420), (398, 520), (384, 590), (380, 626), (378, 664, 0), (240, 664, 0), (242, 610), (240, 560), (232, 500), (232, 440)])
    torso = underpaint(src, top_seen * (1 - belt), wide, dark=0.45, ink=2.4)
    chain_m = area(s, CHAIN) * np.clip(cv2.dilate(bright(src, 0.42, 0.52) * area(s, CHAIN), cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (5, 5))), 0, 1)
    strap_l, strap_r = area(s, STRAP_L), area(s, STRAP_R)
    hip = area(s, [(396, 624, 0), (422, 626, 0), (434, 648, 0), (446, 690, 0), (400, 690, 0)])
    legs = underpaint(patch(src, chain_m, 5), belt * (1 - strap_r) * (1 - area(s, CABLE)) * (1 - vr * 0.999), hip, known=belt * (1 - strap_r) * area(s, [(384, 640), (420, 636), (430, 690), (400, 700)]), ink=2.4)
    c = lambda n, img: Cut(n, img.astype(np.float32))
    return [
        (c("armR", arm_right(src)), "chain", ["uaR", "faR"]),
        (c("hand_open", openh), "rigid", ["h_open"]), (c("hand_horns", horns), "rigid", ["h_horns"]), (c("hand_fist", fist), "rigid", ["h_fist"]),
        (c("upperL", upper), "chain", ["uaL", "faL"]),
        (c("torso", torso), "torso", None),
        (c("legs", legs), (pants_weights, 22), None),
        (c("chain", take(src, chain_m)), "hang", ["root", "chain"]),
        (c("vestL", take(src, vl * (1 - strap_l * 0.0))), "vest", ["chest", "vestL"]),
        (c("vestR", underpaint(src, vr * (1 - strap_r), vr * area(s, [(400, 580, 0), (440, 580, 0), (450, 640, 0), (400, 640, 0)]), known=vr * (1 - strap_r) * area(s, [(380, 560), (412, 570), (412, 620), (384, 624)]))), "vest", ["chest", "vestR"]),
        (c("strapL", take(src, strap_l)), "rigid", ["strapL"]), (c("strapR", take(src, strap_r)), "rigid", ["strapR"]),
        (c("neck", throat), "chain", ["chest", "neck"]),
        (c("head", base), (head_weights, 7), None),
        (c("mouth", mouth), "rigid", ["mshut"]), (c("eyes", eyes), "rigid", ["eshut"]), (c("brow", brow), "rigid", ["brow"]),
        "hair",
        (c("foreL", fore), "chain", ["uaL", "faL"]), (c("mic", grip), "rigid", ["haL"]),
    ]


# What the head, the shoulder or the microphone hides of a lock is filled in with another one.
DONOR = {"p5": ("p3", 0.80), "p6": ("p4", 0.74), "p7": ("p2", 0.66), "p8": ("p5", 0.60), "p9": ("p3", 0.52), "f1": ("p4", 0.85), "f3": ("p2", 0.85), "f4": ("p10", 0.9)}


def locks(k):
    """Straightened locks: (name, group, bone, width, points, strip)."""
    src = paint()
    s = src.shape
    body = area(s, [(340, 300, 0), (357, 324, 0), (400, 350, 0), (446, 360, 0), (454, 380, 0), (472, 408, 0), (484, 440, 0), (520, 480, 0), (500, 560, 0), (330, 560, 0)], 0.5)
    tail = take(src, 1 - np.clip(body + area(s, HEAD) * area(s, [(240, 180, 0), (352, 180, 0), (384, 300, 0), (240, 320, 0)]), 0, 1))
    skin = area(s, [(255, 226, 0), (268, 218, 0), (300, 222, 0), (318, 262, 0), (326, 306, 0), (290, 352, 0), (266, 318, 0), (258, 290, 0)], 0.6)
    fringe = take(src, np.clip(1 - skin - area(s, MIC_L, 1.0) * 1.2 - area(s, NECK) - area(s, VEST_R), 0, 1) * (1 - bright(src, 0.42, 0.60)))
    cut = {name: strip(tail if group == "back" else fringe, pts, width, k, seed=i + 1) for i, (name, group, width, pts) in enumerate(LOCKS)}
    out = []
    for name, group, width, pts in LOCKS:
        img = cut[name]
        if name in DONOR:
            other, tone = DONOR[name]
            h, w = img.shape[:2]
            under = cv2.resize(cut[other], (w, h), interpolation=cv2.INTER_AREA).clip(0, 1)
            under[..., :3] *= tone
            img = over(img, under)
        out.append((name, group, "head", width, pts, img))
    return out


if __name__ == "__main__":
    import sys
    bg = np.array([108, 98, 116], np.float32) / 255
    sheet = np.zeros(paint().shape, np.float32)
    parts = [q for q in layers() if q != "hair"]
    for part, *_ in parts:
        if part.name in ("hand_horns", "hand_fist", "mouth", "eyes"):
            continue
        sheet = over(part.img, sheet)
    show = lambda im: ((im[..., :3] + bg * (1 - im[..., 3:])).clip(0, 1) * 255).astype(np.uint8)[..., ::-1]
    cv2.imwrite(sys.argv[1], np.hstack([show(paint()), show(sheet)]))
