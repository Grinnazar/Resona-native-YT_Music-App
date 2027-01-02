"""Turns pictures of the same thing in front of black and of white into clean cut-outs, and lays many
cut-outs onto one sheet: `assets/bars/<name>.webp` with a list of what lies where in `<name>.txt`."""

import glob
import sys

import numpy as np
from PIL import Image, ImageFilter

GAP = 6  # free pixels around everything, so that small versions of the sheet do not mix neighbours


def pairs(folder, frames=None):
    """Cut-outs from a recording, by frame: colour already multiplied by how solid it is, from 0 to 1."""
    both = list(zip(sorted(glob.glob(f"{folder}-0/p-*.png")), sorted(glob.glob(f"{folder}-1/p-*.png"))))
    if not both:
        sys.exit(f"nothing recorded in {folder}")
    out = {}
    for i in frames if frames is not None else range(len(both)):
        a, b = (np.asarray(Image.open(f).convert("RGB")).astype(np.float32) / 255 for f in both[i])
        out[i] = cut(a, b)
    return out


def cut(dark, light):
    # The background itself, measured in the corners.
    d = np.median(np.concatenate([dark[:40, :40].reshape(-1, 3), dark[:40, -40:].reshape(-1, 3)]), 0)
    l = np.median(np.concatenate([light[:40, :40].reshape(-1, 3), light[:40, -40:].reshape(-1, 3)]), 0)
    alpha = 1 - ((light - dark) / (l - d)).mean(-1)
    # Paper grain on the backgrounds leaves a faint veil.
    alpha = np.clip((alpha - 0.05) / 0.93, 0, 1)
    rgb = np.clip(dark - d * (1 - alpha[..., None]), 0, 1)
    rgb[alpha == 0] = 0
    return np.dstack([rgb, alpha])


def parts(piece, least=60):
    """Everything that hangs together, from left to right: `(mask, left, top, right, bottom)`."""
    solid = piece[..., 3] > 0.3
    parent, runs, last = [], [], []

    def root(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    for y in range(solid.shape[0]):
        edge = np.flatnonzero(np.diff(np.concatenate([[0], solid[y].astype(np.int8), [0]])))
        line = []
        for x0, x1 in zip(edge[::2], edge[1::2]):
            n = len(parent)
            parent.append(n)
            for a, b, m in last:
                if a <= x1 and b >= x0:
                    parent[root(m)] = root(n)
            line.append((x0, x1, n))
            runs.append((y, x0, x1, n))
        last = line
    found = {}
    for y, x0, x1, n in runs:
        found.setdefault(root(n), []).append((y, x0, x1))
    out = []
    for r in found.values():
        if sum(b - a for _, a, b in r) < least:
            continue
        mask = np.zeros(solid.shape, np.uint8)
        for y, a, b in r:
            mask[y, a:b] = 255
        out.append((mask, min(a for _, a, _ in r), r[0][0], max(b for _, _, b in r), max(y for y, _, _ in r) + 1))
    return sorted(out, key=lambda p: p[1])


def loop(recording, least, most):
    """Where a recording repeats itself: how many frames that takes and the first of them."""
    small = [p[::6, ::6].ravel() for p in recording.values()]
    tries = [(float(np.abs(small[s] - small[s + n]).mean()), n, s) for n in range(least, most) for s in range(len(small) - n)]
    return min(tries)[1:]


def only(piece, mask, soft=7):
    """The piece without anything that does not belong to the mask."""
    near = np.asarray(Image.fromarray(mask).filter(ImageFilter.MaxFilter(soft))) > 0
    return piece * near[..., None]


def standing(piece, ground, near=48):
    """The things that touch the ground, each alone, with their feet: `(piece, (x, y))`."""
    out = []
    for mask, a, _, b, bottom in parts(piece):
        if bottom >= ground - near:
            out.append((only(piece, mask), ((a + b) / 2, bottom)))
    return out


def nearest(piece, xs):
    """Splits a row of people into one piece for each, with everything that flies around them."""
    out = [np.zeros_like(piece) for _ in xs]
    for mask, *_ in parts(piece, 12):
        middle = float((mask.sum(0) * np.arange(mask.shape[1], dtype=np.float64)).sum() / mask.sum())
        out[min(range(len(xs)), key=lambda i: abs(xs[i] - middle))] += only(piece, mask, 5)
    return [np.minimum(o, 1) for o in out]


class Sheet:
    def __init__(self):
        self.items = []

    def add(self, name, piece, foot, scale, fine):
        """`scale` makes the recording smaller, `fine` is how many pixels of the sheet are one point."""
        a = piece[..., 3] > 0.02
        ys, xs = np.flatnonzero(a.any(1)), np.flatnonzero(a.any(0))
        x0, x1, y0, y1 = xs[0], xs[-1] + 1, ys[0], ys[-1] + 1
        small = piece[y0:y1, x0:x1]
        w, h = max(2, round((x1 - x0) * scale)), max(2, round((y1 - y0) * scale))
        layers = [np.asarray(Image.fromarray(small[..., i]).resize((w, h), Image.LANCZOS if scale < 1 else Image.BICUBIC)) for i in range(4)]
        small = np.clip(np.dstack(layers), 0, 1)
        self.items.append((name, small, (foot[0] - x0) * scale, (foot[1] - y0) * scale, fine))

    def save(self, path, width=2048, quality=90):
        x, y, row, spots = GAP, GAP, 0, []
        for i in sorted(range(len(self.items)), key=lambda i: -self.items[i][1].shape[0]):
            h, w = self.items[i][1].shape[:2]
            if x + w + GAP > width:
                x, y, row = GAP, y + row + GAP, 0
            spots.append((i, x, y))
            x, row = x + w + GAP, max(row, h)
        height = -(-(y + row + GAP) // 64) * 64
        big = np.zeros((height, width, 4), np.float32)
        lines = []
        for i, x, y in spots:
            name, p, fx, fy, fine = self.items[i]
            h, w = p.shape[:2]
            big[y : y + h, x : x + w] = p
            lines.append((i, f"{name} {x} {y} {w} {h} {fx:.1f} {fy:.1f} {fine:g}"))
        a = big[..., 3:]
        rgb = np.where(a > 0, big[..., :3] / np.maximum(a, 1e-4), 0)
        img = Image.fromarray((np.clip(np.dstack([rgb, a[..., 0]]), 0, 1) * 255 + 0.5).astype(np.uint8), "RGBA")
        img.save(path + ".webp", quality=quality, method=6, alpha_quality=95)
        with open(path + ".txt", "w") as f:
            f.write("\n".join(line for _, line in sorted(lines)) + "\n")
        print(path, img.size, len(lines), "things")
