"""The sheet of the neon bar: neon.py <pictures of neon_town.py and neon_cast.py> <signs.json> <sheet>

Everything that shines lies on the sheet twice: as it looks without power, and only its light. The
light has its glow around it already. `x0`, `x0w`, `x0s` are a house, its windows and its signs."""

import json
import re
import sys

import numpy as np
from PIL import Image, ImageDraw
from sheet import Sheet

RAW, SIGNS, OUT = sys.argv[1:4]
FINE = 2.4  # pixels of the sheet per point
HIGH = 5.0  # pixels per point in the pictures of the houses
STREET = 4  # points from the lower edge of those pictures to the street


def picture(name):
    p = np.asarray(Image.open(f"{RAW}/{name}.png").convert("RGBA")).astype(np.float32) / 255
    return np.dstack([p[..., :3] * p[..., 3:], p[..., 3]])


def richer(rgb, k):
    grey = rgb.mean(-1, keepdims=True)
    return np.clip(grey + (rgb - grey) * k, 0, 1)


def blurred(rgb, r):
    def bell(n):
        d = np.arange(n)[:, None] - np.arange(n)[None]
        k = np.exp(-(d**2) / (2 * r * r)).astype(np.float32)
        return k / k.sum(1).max()

    return np.einsum("ij,jkc->ikc", bell(rgb.shape[0]), np.einsum("ij,kjc->kic", bell(rgb.shape[1]), rgb, optimize=True), optimize=True)


def shine(rgb, fine, k=1.0):
    """Only light: with a glow around whatever is bright."""
    hot = richer(np.maximum(rgb - 0.25, 0) * 1.33, 1.5)
    out = rgb + k * (0.45 * blurred(hot, 0.7 * fine) + 0.55 * blurred(hot, 2.0 * fine) + 0.5 * blurred(hot, 4.5 * fine))
    out = out / np.maximum(out.max(-1, keepdims=True), 1)
    a = out.max(-1)
    a[a < 0.02] = 0
    return np.dstack([out * (a > 0)[..., None], a])


def smaller(p, k):
    size = (round(p.shape[1] * k), round(p.shape[0] * k))
    return np.clip(np.dstack([np.asarray(Image.fromarray(p[..., i]).resize(size, Image.LANCZOS)) for i in range(p.shape[2])]), 0, 1)


def padded(p, by):
    return np.pad(p, ((by, by), (by, by), (0, 0)))


def town(sheet):
    import glob

    for f in sorted(glob.glob(f"{RAW}/*-dark.png")):
        name = f.split("/")[-1][:-9]
        dark = picture(name + "-dark")
        by = int(8 * HIGH)
        foot = (dark.shape[1] / 2 + by, dark.shape[0] - STREET * HIGH + by)
        sheet.add(name, padded(dark, by), foot, FINE / HIGH, FINE)
        for kind, letter in (("win", "w"), ("sign", "s")):
            on = picture(f"{name}-{kind}")
            on = padded(richer(on[..., :3], 1.25), by)
            if on.max() > 0.1:
                k = FINE / HIGH
                sheet.add(name + letter, shine(smaller(on, k), FINE), (foot[0] * k, foot[1] * k), 1, FINE)


def cast(sheet):
    for name, long in (("car", 35), ("cab", 34), ("van", 38)):
        p = picture(name)
        cols, rows = np.flatnonzero((p[..., 3] > 0.3).any(0)), np.flatnonzero((p[..., 3] > 0.3).any(1))
        p[..., :3] = richer(p[..., :3], 1.3)
        sheet.add(name, p, ((cols[0] + cols[-1]) / 2, rows[-1] + 1), long * 3 / (cols[-1] - cols[0]), 3)
    for i in range(3):
        p = picture(f"walker{i}")
        p[..., :3] = richer(p[..., :3], 1.7)
        rows = np.flatnonzero((p[..., 3] > 0.3).any(1))
        sheet.add(f"walker{i}", p, (p.shape[1] / 2, rows[-1] + 1), 17 * 3 / (rows[-1] - rows[0]), 3)
    for name, long, fine in (("whale", 104, 2.4), ("manta", 76, 2.4)):
        for i in range(8):
            p = picture(f"{name}{i}")
            p[..., :3] = richer(p[..., :3], 1.6)
            k = long * fine / p.shape[1]
            p = smaller(p, k)
            on = shine(p[..., :3], fine, 0.6)
            # A little of the body stays, so that one does not see through it completely.
            on[..., 3] = np.maximum(on[..., 3], p[..., 3] * 0.8)
            sheet.add(f"{name}{i}", on, (p.shape[1] / 2, p.shape[0] / 2), 1, fine)


# How tall the frame of each figure is in points, how many poses it has and its name on the sheet.
FIGURES = {"cat_sit": (19, 3), "cat_walk": (19, 6), "koi": (15, 4), "crane": (25, 4), "butterfly": (15, 3), "rabbit": (15, 4), "moon": (17, 1), "tulip": (17, 1), "daisy": (20, 1), "sprig": (18, 1), "sprout": (15, 1), "grass": (11, 1), "lotus": (13, 1), "sparkle": (8, 1)}


def figures(sheet):
    big = 12.0
    for name, fig in json.load(open(SIGNS)).items():
        if name not in FIGURES:
            continue
        tall, count = FIGURES[name]
        w, h = fig["size"]
        k = tall / h * big
        by = int(7 * big)
        size = (int(w * k) + 2 * by, int(h * k) + 2 * by)
        for i, pose in enumerate(fig["poses"][:count]):
            lit, off = Image.new("RGB", size), Image.new("RGBA", size)
            a, b = ImageDraw.Draw(lit), ImageDraw.Draw(off)
            for part, grey in ((1.0, None), (0.42, None)):
                for t in pose["tubes"]:
                    c = tuple(int(t["color"][j : j + 2], 16) for j in (1, 3, 5))
                    if part < 1:
                        c = tuple(int(v + (255 - v) * 0.55) for v in c)
                    thick = 0.95 * part * big * min(1.0, t["width"] / 0.02) ** 0.5
                    pts = [(x * k + by, size[1] - by - y * k) for x, y in t["points"]]
                    for d, col in ((a, c), (b, (74, 72, 96, 230))) if part == 1 else ((a, c),):
                        d.line(pts, fill=col, width=round(thick), joint="curve")
                        for x, y in (pts[0], pts[-1]):
                            d.ellipse((x - thick / 2, y - thick / 2, x + thick / 2, y + thick / 2), fill=col)
            foot = (size[0] / 2, size[1] - by)
            n = name.replace("_", "")
            shrink = FINE / big
            on = smaller(np.asarray(lit).astype(np.float32) / 255, shrink)
            sheet.add(f"{n}{i}s", shine(on, FINE, 0.8), (foot[0] * shrink, foot[1] * shrink), 1, FINE)
            if i == 0 or name == "cat_sit":
                p = np.asarray(off).astype(np.float32) / 255
                sheet.add(f"{n}{i}", np.dstack([p[..., :3] * p[..., 3:], p[..., 3]]), foot, FINE / big, FINE)


if __name__ == "__main__":
    sheet = Sheet()
    town(sheet)
    cast(sheet)
    figures(sheet)
    assert all(re.fullmatch(r"[a-z]+\d*[sw]?", i[0]) for i in sheet.items)
    sheet.save(OUT)
