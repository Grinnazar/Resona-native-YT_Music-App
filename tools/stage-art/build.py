#!/usr/bin/env python3
"""Paints the stage cast and writes atlas.webp, rigs.json and rigs.bin into assets/stage/metal.

    pip install numpy opencv-python-headless skia-python pillow
    python tools/stage-art/build.py [--sheet preview.png]

The guitarist, the dragon and the golem come from `kept/` (his hair is split into locks by
`guitarist.py`), the singer is cut out of `source/singer.png` by `singer.py`, everybody else is drawn
by `drummer.py` and `crowd.py`.
"""
import argparse
import json
import struct
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import cv2
import numpy as np
from PIL import Image

import crowd
import drummer
import guitarist
import singer
from cut import resample, wisp

HERE = Path(__file__).parent
OUT = HERE.parents[1] / "assets" / "stage" / "metal"
KEEP = ("man", "dragon", "golem")
PAD = 4
# Which piece of the guitarist is his hair.
HAIR_ISLE = 2
# The arm that strums.
ARM_ISLE = 4

# A link of physics hair is about this long (canvas px).
LINK = 21
# Canvas px a strip of loose strands is wide.
WISP = 9

# name: (layers, bones, canvas px per unit, atlas px per canvas px, design point, its canvas position, joint softness)
CAST = {
    "singer": (singer.layers, singer.BONES, 0.437, 2.0, (318, 1212), (2345, 1262), 22),
    "drummer": (drummer.layers, drummer.BONES, 0.335, 1.75, (580, 952), (686, 1203), 16),
    **{n: (f, crowd.BONES, 0.250, 1.75, (500, 964), (2006, 1170), 22) for n, f in crowd.FANS.items()},
}


def paint(name):
    layers, _, size, tex, *_ = CAST[name]
    k = max(size * tex * 1.9, 0.9)
    out = []
    for entry in layers(k):
        if entry == "hair":
            out.append(entry)
            continue
        part, kind, bones = entry
        img = part.out(size * tex)
        ys, xs = np.where(img[..., 3] > 0.004)
        if len(xs) == 0:
            continue
        x0, y0 = max(xs.min() - 2, 0), max(ys.min() - 2, 0)
        x1, y1 = min(xs.max() + 3, img.shape[1]), min(ys.max() + 3, img.shape[0])
        out.append((part.name, kind, bones, (x0, y0), img[y0:y1, x0:x1]))
    return name, out


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def weigh(points, kind, names, bones, soft):
    """Vertex weights per bone: `points` are design units."""
    if callable(kind):
        return kind(points)
    joint = {n: (np.array(j, float), np.array(t, float)) for n, _, j, t in bones}
    n = len(points)
    if kind == "rigid":
        return {names[0]: np.ones(n)}
    if kind == "blend":
        return {names[0]: np.full(n, .5), names[1]: np.full(n, .5)}
    if kind == "torso":
        names, soft = ["root", "spine", "chest"], 40
    elif kind == "vest":
        soft = 60
    elif kind == "hang":
        soft = 14
    if names[0] in ("root", "chest") and kind == "chain":
        soft = max(soft, 34)
    unit = lambda v: v / max(np.linalg.norm(v), 1e-6)
    reach = [np.ones(n)]
    for a, b in zip(names, names[1:]):
        j, tip = joint[b]
        into = unit(j - joint[a][0]) if np.linalg.norm(j - joint[a][0]) > 1 else unit(tip - j)
        # The face is not a limb: only what lies towards the chin follows the jaw.
        d = unit(tip - j) if a == "head" else unit(into + unit(tip - j))
        reach.append(reach[-1] * smooth(-soft, soft, (points - j) @ d))
    reach.append(np.zeros(n))
    return {b: reach[i] - reach[i + 1] for i, b in enumerate(names)}


def mesh(img, origin, px_per_unit, kind, names, bones, soft):
    """Grid over the opaque pixels. Returns (atlas-local px, bone ids, weights, triangles)."""
    h, w = img.shape[:2]
    kind, own = kind if isinstance(kind, tuple) else (kind, None)
    cell = own * px_per_unit if own else 1e9 if kind in ("rigid", "blend") else (22 if kind != "torso" else 36) * px_per_unit
    nx, ny = max(int(np.ceil(w / cell)), 1), max(int(np.ceil(h / cell)), 1)
    gx, gy = np.linspace(0, w, nx + 1), np.linspace(0, h, ny + 1)
    a = img[..., 3]
    used, tris, verts = {}, [], []

    def vid(i, j):
        if (i, j) not in used:
            used[(i, j)] = len(verts)
            verts.append((gx[i], gy[j]))
        return used[(i, j)]
    for j in range(ny):
        for i in range(nx):
            box = a[max(int(gy[j]) - 1, 0):int(np.ceil(gy[j + 1])) + 1, max(int(gx[i]) - 1, 0):int(np.ceil(gx[i + 1])) + 1]
            if box.size and box.max() > 0.004:
                p, q, r, s = vid(i, j), vid(i + 1, j), vid(i + 1, j + 1), vid(i, j + 1)
                tris += [(p, q, r), (p, r, s)] if (i + j) % 2 else [(p, q, s), (q, r, s)]
    verts = np.array(verts)
    units = (verts + np.array(origin)) / px_per_unit
    index = {b[0]: i for i, b in enumerate(bones)}
    table = weigh(units, kind, names, bones, soft)
    full = np.zeros((len(verts), len(bones)))
    for b, wgt in table.items():
        full[:, index[b]] += wgt
    top = np.argsort(-full, axis=1)[:, :4]
    wgt = np.take_along_axis(full, top, 1)
    q = np.round(wgt / wgt.sum(1, keepdims=True) * 255).astype(int)
    q[:, 0] += 255 - q.sum(1)
    top[q == 0] = 0
    return verts, units, top, q, tris


def kept():
    """Islands of the untouched characters, cut out along their triangles."""
    atlas = np.asarray(Image.open(HERE / "kept" / "atlas.webp").convert("RGBA")).astype(np.float32) / 255
    atlas = np.concatenate([atlas[..., :3] * atlas[..., 3:], atlas[..., 3:]], -1)
    H, W = atlas.shape[:2]
    meta = json.loads((HERE / "kept" / "rigs.json").read_text())
    blob = (HERE / "kept" / "rigs.bin").read_bytes()
    nv, ni = struct.unpack("<II", blob[4:12])
    vt = np.frombuffer(blob, np.dtype([("p", "<i2", 2), ("uv", "<u2", 2), ("b", "u1", 4), ("w", "u1", 4)]), nv, 12)
    ix = np.frombuffer(blob, "<u2", ni, 12 + nv * 16)
    out = {}
    for c in meta["characters"]:
        if c["name"] not in KEEP:
            continue
        tri = ix[c["first"]:c["first"] + c["count"]].reshape(-1, 3).astype(int)
        parent = {v: v for v in np.unique(tri)}

        def find(v):
            while parent[v] != v:
                parent[v] = parent[parent[v]]
                v = parent[v]
            return v
        for a, b, d in tri:
            parent[find(b)] = find(a)
            parent[find(d)] = find(a)
        groups = {}
        for v in parent:
            groups.setdefault(find(v), []).append(v)
        uv = vt["uv"].astype(np.float64) / 65535 * [W, H]
        where, isles = {}, []
        for root, vs in groups.items():
            q = uv[vs]
            x0, y0 = np.maximum(np.floor(q.min(0)).astype(int) - 2, 0)
            x1, y1 = np.minimum(np.ceil(q.max(0)).astype(int) + 2, [W, H])
            m = np.zeros((y1 - y0, x1 - x0), np.uint8)
            for t in tri:
                if find(t[0]) == root:
                    cv2.fillConvexPoly(m, np.round((uv[t] - [x0, y0])).astype(np.int32), 1)
            m = cv2.dilate(m, np.ones((5, 5), np.uint8))
            for v in vs:
                where[v] = (len(isles), uv[v] - [x0, y0])
            isles.append(atlas[y0:y1, x0:x1] * m[..., None])
        out[c["name"]] = (c["bones"], vt, tri, where, isles)
    return out


def pack(sizes, width):
    """Skyline packer. Returns positions and the height used."""
    sky = [(0, 0, width)]
    pos = [None] * len(sizes)
    for i in sorted(range(len(sizes)), key=lambda i: (-sizes[i][1], -sizes[i][0])):
        w, h = sizes[i][0] + PAD, sizes[i][1] + PAD
        best = None
        for s in range(len(sky)):
            x, y, left = sky[s][0], 0, w
            if x + w > width:
                break
            e = s
            while left > 0:
                y = max(y, sky[e][1])
                left -= sky[e][2]
                e += 1
            if best is None or (y + h, x) < best[:2]:
                best = (y + h, x, y)
        top, x, y = best
        pos[i] = (x + PAD // 2, y + PAD // 2)
        new = []
        for sx, sy, sw in sky:
            for a, b in ((sx, min(sx + sw, x)), (max(sx, x + w), sx + sw)):
                if b > a:
                    new.append((a, sy, b - a))
        new.append((x, top, w))
        sky = sorted(new)
    return pos, max(t for _, t, _ in sky)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--sheet", help="also write a flattened atlas preview")
    args = ap.parse_args()
    with ProcessPoolExecutor() as ex:
        painted = dict(ex.map(paint, CAST))
    old = kept()
    # The guitarist's hair sheet becomes a cap on the skull plus locks.
    sheet = old["man"][4][HAIR_ISLE]
    old["man"][4][HAIR_ISLE] = guitarist.cap(sheet)
    # A second forearm, borrowed from the arm that strums.
    _, vt, _, where, isles = old["man"]
    corner = next(vt["p"][v] / 8 - local / guitarist.DENSITY for v, (isle, local) in where.items() if isle == ARM_ISLE)
    sleeve, sleeve_at = guitarist.forearm(isles[ARM_ISLE], corner)
    isles.append(sleeve)
    _, _, size, tex, design, home, _ = CAST["singer"]
    place = lambda p: (np.asarray(p, float) - design) * size + home
    locks = {
        "man": guitarist.locks(sheet, 2.0),
        "singer": [(n, g, b, w * size, [place(p) for p in pts], img) for n, g, b, w, pts, img in singer.locks(size * tex)],
    }
    # Loose strands in the colours of a middle and a light lock.
    loose = [(n, wisp(locks[n][i][5], 7 + i, WISP, 2.0)) for n in locks for i in (2, 5)]
    strips = [(n, lock) for n, ls in locks.items() for lock in ls]
    solid = {n: [p for p in painted[n] if p != "hair"] for n in CAST}
    images = [img for n in KEEP for img in old[n][4]] + [p[4] for n in CAST for p in solid[n]] + [lock[5] for _, lock in strips] + [img for _, img in loose]
    pos, used = min((pack([(i.shape[1], i.shape[0]) for i in images], w) for w in (2048, 2304, 2560)), key=lambda r: abs(r[1] - 2048) + (r[1] > 2560) * 1e6)
    width = max(p[0] + i.shape[1] for p, i in zip(pos, images)) + PAD
    W, H = int(np.ceil(width / 64) * 64), int(np.ceil(used / 64) * 64)
    atlas = np.zeros((H, W, 4), np.float32)
    for (x, y), img in zip(pos, images):
        atlas[y:y + img.shape[0], x:x + img.shape[1]] = img
    print(f"atlas {W}x{H}, {len(images)} pieces, {sum(i.shape[0] * i.shape[1] for i in images) / (W * H):.0%} full")

    chars, verts, index = [], [], []

    def vertex(p, uv, b, w):
        verts.append(struct.pack("<hhHH4B4B", *np.round(np.asarray(p) * 8).astype(int), *np.clip(np.round(np.asarray(uv) / [W, H] * 65535), 0, 65535).astype(int), *map(int, b), *map(int, w)))
    at = 0
    for n in KEEP:
        bones, vt, tri, where, isles = old[n]
        ids, first, hair = {}, len(index), None
        gone = set()
        if n == "man":
            gone = {i for i, b in enumerate(bones) if b["name"].startswith("h") and b["name"][1] in "ABC"}
            skull = next(i for i, b in enumerate(bones) if b["name"] == "head")
            hair = first + 3 * sum(where[t[0]][0] < HAIR_ISLE for t in tri) + 6
            bones = bones[:len(bones) - len(gone)]
            (x, y), (ex, ey) = guitarist.ELBOW, guitarist.CUFF
            bones.append(dict(name="foR", parent=next(i for i, b in enumerate(bones) if b["name"] == "uaR"), x=x, y=y, ex=ex, ey=ey))
        for v in where:
            ids[v] = len(verts)
            isle, local = where[v]
            b, w = vt["b"][v], vt["w"][v]
            if n == "man" and isle == HAIR_ISLE:
                b, w = (skull, 0, 0, 0), (255, 0, 0, 0)
            vertex(vt["p"][v] / 8, local + pos[at + isle], b, w)
        body = [ids[v] for v in tri.ravel()]
        if n == "man":
            # On top of the body, behind the head and the guitar.
            under = 3 * sum(where[t[0]][0] == 0 for t in tri)
            h, w = sleeve.shape[:2]
            quad = []
            for u in ((0, 0), (w, 0), (w, h), (0, h)):
                quad.append(len(verts))
                vertex(sleeve_at + np.array(u) / guitarist.DENSITY, np.array(u) + pos[at + len(isles) - 1], (len(bones) - 1, 0, 0, 0), (255, 0, 0, 0))
            a, b, c, d = quad
            body[under:under] = [a, b, c, a, c, d]
            assert min(gone) >= len(bones) - 1
        index += body
        chars.append(dict(name=n, first=first, count=len(index) - first, bones=bones, **({"hair": hair} if hair else {})))
        at += len(isles)
    for n, (_, bones, size, tex, design, home, soft) in CAST.items():
        place = lambda p: (np.asarray(p, float) - design) * size + home
        first, hair = len(index), None
        for entry in painted[n]:
            if entry == "hair":
                hair = len(index)
                continue
            part, kind, names, origin, img = entry
            v, units, b, w, tris = mesh(img, origin, size * tex, kind, names, bones, soft)
            base = len(verts)
            for q, u, bb, ww in zip(v, units, b, w):
                vertex(place(u), q + pos[at], bb, ww)
            index += [base + t for tr in tris for t in tr]
            at += 1
        ids = {b[0]: i for i, b in enumerate(bones)}
        rig = []
        for bn, parent, j, t in bones:
            (x, y), (ex, ey) = place(j), place(t)
            rig.append(dict(name=bn, parent=ids[parent] if parent else -1, x=round(x, 2), y=round(y, 2), ex=round(ex, 2), ey=round(ey, 2)))
        chars.append(dict(name=n, first=first, count=len(index) - first, bones=rig, **({"hair": hair} if hair else {})))
    for n, (name, group, bone, w, pts, img) in strips:
        c = next(c for c in chars if c["name"] == n)
        (x, y), (h_, w_) = pos[at], img.shape[:2]
        length = np.hypot(*np.diff(np.asarray(pts, float), axis=0).T).sum()
        line, _ = resample(pts, int(np.clip(round(length / LINK), 3, 8)) + 1)
        c.setdefault("locks", []).append(dict(
            name=name, group=group, bone=next(i for i, b in enumerate(c["bones"]) if b["name"] == bone), width=round(float(w), 2),
            uv=[round(v, 6) for v in (x / W, y / H, (x + w_) / W, (y + h_) / H)], path=[[round(float(v), 2) for v in p] for p in line]))
        at += 1
    for n, img in loose:
        c = next(c for c in chars if c["name"] == n)
        (x, y), (h_, w_) = pos[at], img.shape[:2]
        c.setdefault("wisps", []).append([round(v, 6) for v in (x / W, y / H, (x + w_) / W, (y + h_) / H)])
        at += 1
    assert len(verts) < 65536
    (OUT / "rigs.bin").write_bytes(b"RRIG" + struct.pack("<II", len(verts), len(index)) + b"".join(verts) + np.array(index, "<u2").tobytes())
    (OUT / "rigs.json").write_text(json.dumps(dict(atlas=[W, H], characters=chars), separators=(",", ":")))

    a = np.clip(atlas[..., 3:], 0, 1)
    col = np.where(a > 0.004, atlas[..., :3] / np.maximum(a, 1e-4), 0)
    # Colour bleeds into the transparent border so lossy compression cannot darken the edges.
    known = (a[..., 0] > 0.5).astype(np.float32)
    blur = cv2.GaussianBlur(col.astype(np.float32) * known[..., None], (0, 0), 3) / np.maximum(cv2.GaussianBlur(known, (0, 0), 3), 1e-3)[..., None]
    col = np.where(a > 0.5, col, np.where(a > 0.004, col * a + blur * (1 - a), blur))
    rgba = np.concatenate([np.clip(col, 0, 1), a], -1)
    Image.fromarray((rgba * 255 + 0.5).astype(np.uint8)).save(OUT / "atlas.webp", quality=90, alpha_quality=95, method=6)
    print(f"{len(verts)} vertices, {len(index) // 3} triangles, atlas.webp {(OUT / 'atlas.webp').stat().st_size // 1024} KB")
    if args.sheet:
        bg = np.array([108, 98, 116], np.float32) / 255
        Image.fromarray(((atlas[..., :3] + bg * (1 - a)) * 255).clip(0, 255).astype(np.uint8)).save(args.sheet)


if __name__ == "__main__":
    main()
