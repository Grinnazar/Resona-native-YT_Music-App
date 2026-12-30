"""Building blocks for the places of the neon quarter. Runs inside Blender. Metres, Z up."""
import bpy, json, math, os, random
import numpy as np
HERE, TOOLS = os.environ['NEON_WORK'], os.environ['NEON_TOOLS']
PRINT = json.load(open(f'{TOOLS}/print.json'))
LAYERS = ['plaster', 'asphalt', 'concrete', 'brick', 'tiles', 'shutter', 'metal', 'wood', 'pavers', 'peeling', 'rust', 'leather', 'plain']
# How much brighter a lamp is for its surroundings than for the eye.
LIGHT = 7.0
# What the shader does with a surface.
# paint: only the bright parts of the print are there
# house: a wall full of windows, aux is its number. bar: this lamp is part of an equaliser, aux is its band
F_PRINT, F_PAINT, F_WET, F_GLASS, F_TUBE, F_COVER, F_SOFT, F_BAR, F_HOUSE = 1, 2, 4, 8, 16, 32, 64, 64, 128


def srgb(h):
    h = h.lstrip('#')
    return tuple(int(h[i:i + 2], 16) / 255 for i in (0, 2, 4))


def lin(c):
    return tuple(x / 12.92 if x <= .04045 else ((x + .055) / 1.055) ** 2.4 for x in c)


_mats = {}


def mat(layer='plain', color='#808080', rough=1.0, group=-1, power=0.0, aux=0, flags=0):
    """rough: factor on the roughness of the surface. group: the lamp that feeds it. aux: number for flicker."""
    key = f'{layer}|{color}|{rough}|{group}|{power}|{aux}|{flags}'
    if key in _mats and _mats[key].name in bpy.data.materials:
        return _mats[key]
    m = bpy.data.materials.new(key[:60])
    m['layer'], m['tint'], m['rough'], m['group'], m['power'], m['aux'], m['flags'] = LAYERS.index(layer), list(srgb(color)), rough, group, power, aux, flags
    m.use_nodes = True
    n = m.node_tree.nodes
    p = n.get('Principled BSDF') or n.new('ShaderNodeBsdfPrincipled')
    base = lin(srgb(color))
    p.inputs['Base Color'].default_value = (*[c * .7 for c in base], 1)
    p.inputs['Roughness'].default_value = min(1, max(.05, {'tiles': .25, 'metal': .4, 'shutter': .4, 'plain': .5}.get(layer, .6) * rough))
    if flags & F_PRINT:
        t = n.new('ShaderNodeTexImage'); t.image = bpy.data.images.get('print.png') or bpy.data.images.load(f'{HERE}/tex/print.png')
        u = n.new('ShaderNodeUVMap'); u.uv_map = 'print'
        m.node_tree.links.new(u.outputs[0], t.inputs[0]); m.node_tree.links.new(t.outputs[0], p.inputs['Base Color'])
        if power: m.node_tree.links.new(t.outputs[0], p.inputs['Emission Color'])
    elif power:
        p.inputs['Emission Color'].default_value = (*base, 1)
    if flags & F_WET:
        p.inputs['Roughness'].default_value = .12
    if flags & F_GLASS:
        p.inputs['Alpha'].default_value = .12; p.inputs['Roughness'].default_value = .03
    p.inputs['Emission Strength'].default_value = power
    if power:
        # For the picture a lamp is as bright as it says, for its surroundings much brighter.
        q, a, b = n.new('ShaderNodeLightPath'), n.new('ShaderNodeMath'), n.new('ShaderNodeMath')
        a.operation, b.operation = 'MAXIMUM', 'MULTIPLY_ADD'
        link = m.node_tree.links.new
        link(q.outputs['Is Camera Ray'], a.inputs[0]); link(q.outputs['Is Glossy Ray'], a.inputs[1]); link(a.outputs[0], b.inputs[0])
        b.inputs[1].default_value, b.inputs[2].default_value = power * (1 - LIGHT), power * LIGHT
        link(b.outputs[0], p.inputs['Emission Strength'])
    _mats[key] = m
    return m


def rot(axis, a):
    c, s = math.cos(a), math.sin(a)
    return np.array({'x': [[1, 0, 0], [0, c, -s], [0, s, c]], 'y': [[c, 0, s], [0, 1, 0], [-s, 0, c]], 'z': [[c, -s, 0], [s, c, 0], [0, 0, 1]]}[axis])


class Set:
    """Collects shapes; `finish` turns them into Blender objects of one collection."""

    def __init__(self, name, seed=1):
        self.name, self.parts, self.marks, self.rng = name, {}, {}, random.Random(seed)
        self.move = [(np.eye(3), np.zeros(3))]

    # ---- places
    def at(self, x=0, y=0, z=0, turn=0.0, tilt=None):
        """with s.at(...): everything inside is moved and turned."""
        class _In:
            def __enter__(_):
                r, t = self.move[-1]
                m = rot('z', turn) if tilt is None else rot('z', turn) @ rot(*tilt)
                self.move.append((r @ m, t + r @ np.array([x, y, z], float)))
            def __exit__(_, *a): self.move.pop()
        return _In()

    def mark(self, name, *p):
        r, t = self.move[-1]
        self.marks.setdefault(name, []).append([round(float(v), 4) for v in t + r @ np.array(p, float)])

    def add(self, obj, verts, faces, m, smooth=False, uvs=None):
        r, t = self.move[-1]
        v = np.asarray(verts, float) @ r.T + t
        self.parts.setdefault(obj, []).append((v, faces, m, smooth, uvs))

    # ---- shapes
    def box(self, c, size, m, b=0.0, obj='box', turn=0.0, skip=''):
        """c: centre, b: bevel. skip: sides to leave out, for example 'b' bottom, 'k' back (+y), 'f' front, 'l', 'r', 't'."""
        x, y, z = (s / 2 for s in size)
        b = min(b, x * .9, y * .9, z * .9)
        r = rot('z', turn)
        if b <= 0:
            v = [(sx * x, sy * y, sz * z) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]
            f = {'l': (0, 1, 3, 2), 'r': (4, 6, 7, 5), 'f': (0, 4, 5, 1), 'k': (2, 3, 7, 6), 'b': (0, 2, 6, 4), 't': (1, 5, 7, 3)}
            self.add(obj, np.array(v) @ r.T + c, [q for k, q in f.items() if k not in skip], m)
            return
        v, ids = [], {}
        for sx in (-1, 1):
            for sy in (-1, 1):
                for sz in (-1, 1):
                    for a in range(3):
                        p = [sx * (x - b), sy * (y - b), sz * (z - b)]
                        p[a] = [sx * x, sy * y, sz * z][a]
                        ids[sx, sy, sz, a] = len(v); v.append(p)
        f = []
        for a in range(3):
            o = [k for k in range(3) if k != a]
            for s in (-1, 1):
                if ['lr', 'fk', 'bt'][a][s > 0] in skip: continue
                q = []
                for p1, p2 in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    k = [0, 0, 0]; k[a], k[o[0]], k[o[1]] = s, p1, p2; q.append(ids[(*k, a)])
                f.append(q if (s > 0) == (a != 1) else q[::-1])
            for s1 in (-1, 1):
                for s2 in (-1, 1):
                    k0, k1 = [0, 0, 0], [0, 0, 0]
                    k0[a], k1[a] = -1, 1
                    for k in (k0, k1): k[o[0]], k[o[1]] = s1, s2
                    q = [ids[(*k0, o[0])], ids[(*k1, o[0])], ids[(*k1, o[1])], ids[(*k0, o[1])]]
                    f.append(q if (s1 * s2 > 0) != (a != 1) else q[::-1])
        for sx in (-1, 1):
            for sy in (-1, 1):
                for sz in (-1, 1):
                    q = [ids[sx, sy, sz, a] for a in range(3)]
                    f.append(q if sx * sy * sz > 0 else q[::-1])
        self.add(obj, np.array(v) @ r.T + c, f, m)

    def quad(self, c, w, h, m, face='-y', pic=None, obj='quad', turn=0.0, tilt=0.0, flip=False):
        """Flat picture. face: where it looks."""
        a = {'-y': 0, '+x': math.pi / 2, '+y': math.pi, '-x': -math.pi / 2}.get(face, 0)
        v = np.array([(-w / 2, 0, -h / 2), (w / 2, 0, -h / 2), (w / 2, 0, h / 2), (-w / 2, 0, h / 2)])
        v = v @ rot('y', turn).T @ rot('x', tilt).T
        if face == '+z': v = v @ rot('x', -math.pi / 2).T
        elif face == '-z': v = v @ rot('x', math.pi / 2).T
        else: v = v @ rot('z', a).T
        u = None
        if pic is not None:
            x0, y0, x1, y1 = PRINT[pic] if isinstance(pic, str) else pic
            if flip: x0, x1 = x1, x0
            u = [[(x0, y0), (x1, y0), (x1, y1), (x0, y1)]]
        self.add(obj, v + c, [(0, 1, 2, 3)], m, uvs=u)

    def tube(self, pts, r, m, seg=8, obj='tube', closed=False, caps=True, r2=None):
        p = np.asarray(pts, float)
        n = len(p)
        if closed: d = np.roll(p, -1, 0) - np.roll(p, 1, 0)
        else: d = np.gradient(p, axis=0)
        d /= np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-9)
        up = np.array([0, 0, 1.0]) if abs(d[0][2]) < .9 else np.array([1.0, 0, 0])
        a = np.cross(d[0], up); a /= np.linalg.norm(a)
        rings = []
        for i in range(n):
            a = a - d[i] * (a @ d[i]); a /= max(np.linalg.norm(a), 1e-9)
            b = np.cross(d[i], a)
            rr = r if r2 is None else r + (r2 - r) * i / (n - 1)
            t = np.arange(seg) / seg * math.tau
            rings.append(p[i] + rr * (np.cos(t)[:, None] * a + np.sin(t)[:, None] * b))
        f = [(i * seg + k, i * seg + (k + 1) % seg, ((i + 1) % n) * seg + (k + 1) % seg, ((i + 1) % n) * seg + k) for i in range(n if closed else n - 1) for k in range(seg)]
        if caps and not closed: f += [tuple(range(seg))[::-1], tuple((n - 1) * seg + k for k in range(seg))]
        self.add(obj, np.concatenate(rings), f, m, smooth=True)

    def cyl(self, a, b, r, m, seg=14, obj='cyl', r2=None, bevel=0.0):
        a, b = np.asarray(a, float), np.asarray(b, float)
        if bevel:
            d = (b - a) / np.linalg.norm(b - a); q = r if r2 is None else r2
            self.lathe([(0, r - bevel), (0, r - bevel), (bevel, r), (np.linalg.norm(b - a) - bevel, q), (np.linalg.norm(b - a), q - bevel)], a, d, m, seg, obj)
        else: self.tube([a, b], r, m, seg, obj, r2=r2)

    def lathe(self, prof, at, axis, m, seg=20, obj='lathe', caps=True):
        """prof: (height along the axis, radius)."""
        d = np.asarray(axis, float); d /= np.linalg.norm(d)
        up = np.array([0, 0, 1.0]) if abs(d[2]) < .9 else np.array([1.0, 0, 0])
        a = np.cross(d, up); a /= np.linalg.norm(a); b = np.cross(d, a)
        t = np.arange(seg) / seg * math.tau
        ring = np.cos(t)[:, None] * a + np.sin(t)[:, None] * b
        v = np.concatenate([np.asarray(at, float) + d * h + ring * max(r, 1e-4) for h, r in prof])
        n = len(prof)
        f = [(i * seg + k, i * seg + (k + 1) % seg, (i + 1) * seg + (k + 1) % seg, (i + 1) * seg + k) for i in range(n - 1) for k in range(seg)]
        if caps: f += [tuple(range(seg))[::-1], tuple((n - 1) * seg + k for k in range(seg))]
        self.add(obj, v, f, m, smooth=True)

    def ball(self, c, r, m, seg=14, obj='ball', squash=1.0):
        k = seg // 2
        self.lathe([(-r * squash * math.cos(i / k * math.pi), r * math.sin(i / k * math.pi)) for i in range(k + 1)], c, (0, 0, 1), m, seg, obj, caps=False)

    def wire(self, a, b, sag, m, r=.012, n=14, obj='wires', seg=5):
        a, b = np.asarray(a, float), np.asarray(b, float)
        t = np.linspace(0, 1, n)[:, None]
        p = a + (b - a) * t; p[:, 2] -= (4 * sag * t * (1 - t))[:, 0]
        self.tube(p, r, m, seg, obj, caps=False)
        return p

    def pipe(self, pts, r, m, obj='pipes', seg=10, bend=None, clips=None):
        """Polyline with round corners."""
        p = [np.asarray(q, float) for q in pts]; bend = bend or r * 2.2
        out = [p[0]]
        for i in range(1, len(p) - 1):
            a, b = p[i - 1] - p[i], p[i + 1] - p[i]; la, lb = np.linalg.norm(a), np.linalg.norm(b)
            k = min(bend, la * .45, lb * .45); a, b = p[i] + a / la * k, p[i] + b / lb * k
            out += [a * (1 - t) ** 2 + p[i] * 2 * t * (1 - t) + b * t * t for t in np.linspace(0, 1, 6)]
        out.append(p[-1])
        self.tube(out, r, m, seg, obj)
        if clips is not None:
            for i in range(len(p) - 1):
                L = np.linalg.norm(p[i + 1] - p[i])
                for k in range(1, int(L / 1.1) + 1):
                    q = p[i] + (p[i + 1] - p[i]) * (k / (int(L / 1.1) + 1)); self.cyl(q - (p[i + 1] - p[i]) / L * .015, q + (p[i + 1] - p[i]) / L * .015, r * 1.35, clips, 10, obj)

    def letters(self, text, c, size, font, tube=None, r=.03, face=None, depth=.0, back=None, obj='letters', align='CENTER', space=1.0, aux0=None, group=0, power=6.0, color='#ff40c0', same=False, fine=1.0):
        """Neon letters: a glass tube around every letter, a lit face behind it. Returns the middle of each letter."""
        cu = bpy.data.curves.new('t', 'FONT'); cu.body = text; cu.size = size; cu.font = bpy.data.fonts.load(font, check_existing=True); cu.align_x = align; cu.space_character = space; cu.resolution_u = 4
        o = bpy.data.objects.new('t', cu); bpy.context.scene.collection.objects.link(o)
        bpy.context.view_layer.update()
        me = bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get()))
        fv = np.array([v.co[:] for v in me.vertices]); ff = [tuple(p.vertices) for p in me.polygons]
        # Outlines of all letters.
        edges = {}
        for p in ff:
            for i in range(len(p)):
                e = (p[i], p[(i + 1) % len(p)]); k = tuple(sorted(e)); edges[k] = None if k in edges else e
        nxt = {e[0]: e[1] for e in edges.values() if e}
        loops = []
        while nxt:
            s, l = next(iter(nxt)), []
            while s in nxt: l.append(s); s = nxt.pop(s)
            loops.append(l)
        bpy.data.objects.remove(o); bpy.data.meshes.remove(me); bpy.data.curves.remove(cu)
        to = lambda q, y: np.stack([q[:, 0], np.full(len(q), y), q[:, 1]], 1) + c
        # Islands of faces belong to one letter; letters are told apart by x.
        order = sorted({round(float(min(fv[l][:, 0])), 3) for l in loops})
        xs = [(min(fv[l][:, 0]), max(fv[l][:, 0])) for l in loops]
        outer = [i for i, a in enumerate(xs) if not any(j != i and b[0] <= a[0] + 1e-4 and b[1] >= a[1] - 1e-4 for j, b in enumerate(xs))]
        outer.sort(key=lambda i: xs[i][0])
        own = lambda x: next((k for k, i in enumerate(outer) if xs[i][0] - 1e-3 <= x <= xs[i][1] + 1e-3), 0)
        for l in loops:
            q = fv[l]; k = own(q[:, 0].mean())
            # Even steps along the outline make a smooth tube.
            q = np.concatenate([q, q[:1]]); L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]); n = max(10, int(L[-1] / max(size * .055 / fine, .012)))
            s = np.linspace(0, L[-1], n, endpoint=False); q = np.stack([np.interp(s, L, q[:, i]) for i in range(3)], 1)
            self.tube(to(q, -.02), r, mat('plain', color, .3, group, power, (aux0 if same else aux0 + k) if aux0 is not None else 0, F_TUBE), 7 if fine >= 1 else 5, obj, closed=True)
        if face:
            for k, i in enumerate(outer):
                fs = [f for f in ff if xs[i][0] - 1e-3 <= fv[list(f)][:, 0].mean() <= xs[i][1] + 1e-3]
                self.add(obj + '_face', to(fv, .0), [tuple(f) for f in fs], mat('plain', face, .5, group, power * .16, (aux0 if same else aux0 + k) if aux0 is not None else 0))
        return [[float(np.mean(xs[i])) + c[0], c[1], c[2] + size * .35] for i in outer]

    # ---- Blender objects
    def finish(self, sharp=math.radians(38)):
        col = bpy.data.collections.new(self.name); bpy.context.scene.collection.children.link(col)
        total = 0
        for name, parts in self.parts.items():
            verts, faces, mats, idx, smooth, uv, base = [], [], [], [], [], [], 0
            for v, f, m, sm, u in parts:
                verts.append(v)
                if m not in mats: mats.append(m)
                k = mats.index(m)
                for i, q in enumerate(f):
                    faces.append(tuple(int(x) + base for x in q)); idx.append(k); smooth.append(sm)
                    uv += list(u[i]) if u else [(0, 0)] * len(q)
                base += len(v)
            me = bpy.data.meshes.new(name); me.from_pydata(np.concatenate(verts).tolist(), [], faces)
            for m in mats: me.materials.append(m)
            me.polygons.foreach_set('material_index', idx); me.polygons.foreach_set('use_smooth', smooth)
            l = me.uv_layers.new(name='print'); l.uv.foreach_set('vector', np.array(uv, np.float32).reshape(-1))
            me.validate(); me.update()
            if any(smooth): me.set_sharp_from_angle(angle=sharp)
            o = bpy.data.objects.new(name, me); col.objects.link(o); total += len(faces)
        col['marks'] = json.dumps(self.marks)
        print(self.name, len(self.parts), 'objects', total, 'faces')
        return col
