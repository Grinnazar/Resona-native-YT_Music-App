"""The guitarist himself is kept as he is; this turns his painted hair into separate locks.

Points are pixels of the hair island in `kept/atlas.webp` (two per canvas pixel)."""
import cv2
import numpy as np

from cut import Cut, area, strip

DENSITY = 2.0
LOCKS = [
    # Behind first: the long dark underside, then the lit locks on top.
    ("m11", 40, [(306, 192), (268, 200), (224, 216), (182, 232), (142, 236), (104, 226), (84, 216)]),
    ("m10", 40, [(312, 190), (272, 194), (222, 206), (172, 214), (126, 212), (88, 214), (66, 226), (57, 240)]),
    ("m9", 38, [(320, 192), (280, 186), (226, 192), (174, 196), (128, 188), (86, 172), (46, 176), (18, 192), (7, 206)]),
    ("m8", 38, [(328, 194), (288, 176), (232, 174), (180, 176), (134, 166), (96, 152), (62, 150), (34, 162)]),
    ("m7", 38, [(336, 198), (296, 168), (240, 160), (188, 158), (142, 146), (100, 130), (56, 126), (26, 120), (13, 108)]),
    ("m6", 40, [(344, 200), (304, 160), (250, 146), (200, 140), (152, 124), (110, 100), (76, 84), (52, 82)]),
    ("m5", 40, [(352, 202), (314, 152), (262, 130), (212, 118), (162, 98), (116, 78), (70, 68), (34, 62), (14, 41)]),
    ("m4", 40, [(358, 200), (324, 144), (274, 116), (224, 102), (180, 82), (144, 58), (116, 42), (104, 37)]),
    ("m3", 38, [(364, 196), (334, 136), (288, 106), (238, 92), (196, 66), (164, 36), (136, 16), (105, 8)]),
    ("m2", 34, [(368, 190), (342, 130), (302, 98), (252, 84), (212, 68), (190, 42), (178, 20), (174, 6)]),
    ("m1", 24, [(372, 182), (350, 126), (318, 98), (284, 86), (260, 68), (248, 46), (243, 38)]),
    ("m0", 18, [(376, 176), (372, 150), (358, 128), (340, 112), (324, 100), (316, 86)]),
]


def canvas(p):
    return (np.asarray(p, float) - 2) / DENSITY + (187.0, 716.0)


def locks(hair, k):
    """`hair` is the painted sheet, premultiplied. Points come back in canvas pixels."""
    painted = hair.astype(np.float32)
    # The gaps between the tips still hold pieces of the old sky and of the skin.
    rgb = painted[..., :3] / np.maximum(painted[..., 3:], 1e-3)
    value = rgb.max(-1)
    pale = np.clip((rgb[..., 2] / np.maximum(value, 1e-3) - 0.72) / 0.10, 0, 1) * np.clip((value - 0.17) / 0.06, 0, 1)
    pale = np.maximum(pale, np.clip((rgb.min(-1) - 0.34) / 0.08, 0, 1))
    clean = painted * (1 - cv2.dilate(pale.astype(np.float32), np.ones((3, 3))))[..., None]
    out = []
    for i, (name, width, pts) in enumerate(LOCKS):
        own = strip(clean, pts, width, k / DENSITY, seed=40 + i)
        out.append((name, "front", "head", width / DENSITY, [tuple(canvas(p)) for p in pts], own))
    # Holes in one lock are filled with the next one.
    done = []
    for i, (name, group, bone, width, pts, img) in enumerate(out):
        other = cv2.resize(out[(i + 3) % 10][5], img.shape[1::-1], interpolation=cv2.INTER_AREA).clip(0, 1)
        other[..., :3] *= 0.62
        done.append((name, group, bone, width, pts, np.clip(img + other * (1 - img[..., 3:]), 0, 1)))
    return done


def cap(hair):
    """What stays on the skull and covers the roots."""
    h = hair.astype(np.float32)
    m = area(h.shape, [(384, 150), (372, 118), (346, 108), (318, 96), (296, 92), (276, 110), (270, 140), (276, 170), (288, 196), (300, 194), (326, 200), (346, 208), (372, 212), (388, 190)], 0)
    d = cv2.distanceTransform((m > 0.5).astype(np.uint8), cv2.DIST_L2, 5)
    y, x = np.mgrid[:h.shape[0], :h.shape[1]]
    left = np.clip((x - 270) / 46, 0, 1)
    rng = np.random.default_rng(3)
    streaks = cv2.GaussianBlur(rng.normal(size=h.shape[:2]).astype(np.float32), (0, 0), sigmaX=14, sigmaY=1.6)
    left = np.clip(left * 1.7 - 0.35 + 7 * left * (1 - left) * streaks / max(np.abs(streaks).max(), 1e-6), 0, 1)
    rgb = h[..., :3] / np.maximum(h[..., 3:], 1e-3)
    pale = np.clip((rgb.min(-1) - 0.40) / 0.08, 0, 1)
    return h * (np.clip(d / 2, 0, 1) * left * (1 - pale))[..., None]


# The arm on the neck was painted as a stub, because the guitar hid the rest. His other sleeve, from
# the elbow to the cuff, stands in for it when he holds the guitar up. Canvas pixels.
SLEEVE = [(205, 962), (206, 948), (213, 938), (226, 933), (239, 938), (248, 951), (260, 973), (272, 984), (287, 994), (281, 1008), (272, 1020), (263, 1019), (247, 1004), (229, 987), (213, 972)]
ELBOW, CUFF = (226, 953), (278, 1005)


def forearm(isle, origin):
    """`origin` is the canvas position of the arm's sheet. Returns the sheet, its corner and its size on the canvas."""
    local = (np.array(SLEEVE, float) - origin) * DENSITY
    img = isle.astype(np.float32) * area(isle.shape, local, 0.6)[..., None]
    x0, y0 = np.maximum(np.floor(local.min(0)).astype(int) - 3, 0)
    x1, y1 = np.ceil(local.max(0)).astype(int) + 3
    return img[y0:y1, x0:x1], np.array(origin) + np.array([x0, y0]) / DENSITY
