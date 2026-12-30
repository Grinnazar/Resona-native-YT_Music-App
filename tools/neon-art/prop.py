"""Things that move: turns a Set of the kit into one .nm file. An object called wing.L.top hangs on the bone wing.L.
./bl.sh --python prop.py -- props.py [names]"""
import sys, math, os, json
import numpy as np
HERE, TOOLS = os.environ['NEON_WORK'], os.environ['NEON_TOOLS']
sys.path.insert(0, TOOLS)
import bpy
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import nm, kit
from kit import *

METAL = {'metal': .85, 'shutter': .6, 'rust': .2}
ROUGH = {'metal': .38, 'tiles': .3, 'leather': .55, 'plain': .5, 'rust': .8, 'wood': .6}


def write(s, bones=(), glass=(), screens=(), silk=(), ground=True, edge=38):
    """bones: (name, pivot) or (name, pivot, the bone it hangs on). mat power: light in its own colour."""
    names = ['root'] + [b[0] for b in bones]; pivots = [(0, 0, 0)] + [b[1] for b in bones]
    parents = [-1] + [names.index(b[2]) if len(b) > 2 else 0 for b in bones]
    def bone_of(name): return max((i for i, n in enumerate(names) if name == n or name.startswith(n + '.')), key=lambda i: len(names[i]), default=0)
    col = s.finish(math.radians(edge)); V, N, U, T, M, K, B, F, base = [], [], [], [], [], [], [], [], 0
    allv, allf = [], []
    for o in col.objects:
        me = o.data; b0 = len(allv); allv += [v.co[:] for v in me.vertices]; allf += [[b0 + i for i in p.vertices] for p in me.polygons]
    if ground: b0 = len(allv); allv += [(-50, -50, -.001), (50, -50, -.001), (50, 50, -.001), (-50, 50, -.001)]; allf.append([b0, b0 + 1, b0 + 2, b0 + 3])
    tree = BVHTree.FromPolygons(allv, allf)
    rays = [Vector((math.sqrt(1 - z * z) * math.cos(i * 2.39996), math.sqrt(1 - z * z) * math.sin(i * 2.39996), z)) for i, z in enumerate(np.linspace(.08, .98, 28))]
    size = float(np.ptp(np.array(allv)[:-4 if ground else None], 0).max())
    cache = {}
    def open_(p, n):
        k = (round(p.x, 3), round(p.y, 3), round(p.z, 3), round(n.x, 1), round(n.y, 1), round(n.z, 1))
        if k not in cache:
            up = Vector((0, 0, 1)) if abs(n.z) < .9 else Vector((1, 0, 0)); t = n.cross(up).normalized(); b = n.cross(t); hit = 0
            for r in rays:
                h = tree.ray_cast(p + n * .002 * size, t * r.x + b * r.y + n * r.z, size * .5)
                if h[0] is not None: hit += 1 - h[3] / (size * .5)
            cache[k] = max(.08, 1 - hit / len(rays)) ** 1.3
        return cache[k]
    for o in col.objects:
        me = o.data; me.calc_loop_triangles(); bone = bone_of(o.name)
        uv = me.uv_layers['print'].uv
        for t in me.loop_triangles:
            m = me.materials[t.material_index]; pw = float(m['power']); lay = LAYERS[int(m['layer'])]
            surf = 4 if o.name in glass else 9 if o.name in silk else 3 if o.name in screens else 5 if pw > 0 and int(m['group']) == 0 else 0
            for l, v in zip(t.loops, t.vertices):
                p = me.vertices[v].co; n = Vector(me.corner_normals[l].vector); V.append(p[:]); N.append(n[:]); U.append(uv[l].vector[:])
                T.append([*m['tint'], open_(p, n)]); M.append([min(1, ROUGH.get(lay, .8) * float(m['rough'])), METAL.get(lay, 0), min(1, pw), 0]); K.append(surf); B.append(bone)
    V, N, U = np.array(V, np.float32), np.array(N, np.float32), np.array(U, np.float32)
    lo, hi, ulo, uhi = V.min(0), V.max(0), U.min(0), U.max(0); K, B = np.array(K, np.uint8), np.array(B, np.uint8)
    n = len(V); bw = np.zeros((n, 4), np.uint8); bw[:, 0] = 255; bi = np.zeros((n, 4), np.uint8); bi[:, 0] = B
    cols = [nm.unorm16(V, lo, hi), K[:, None], np.zeros((n, 1), np.uint8), nm.oct16(N), nm.oct16(np.tile([0, 0, 1.], (n, 1))), nm.unorm16(U, ulo, uhi), nm.u8(T), nm.u8(M), bi, bw]
    first, inv = nm.dedupe(cols); tri = inv.reshape(-1, 3); tk = K[::3]; o = np.argsort(tk, kind='stable'); tri, tk = tri[o], tk[o]; tri, old = nm.order(tri, len(first)); first = first[old]
    raw = np.concatenate([np.ascontiguousarray(c[first]).view(np.uint8).reshape(len(first), -1) for c in cols], 1); assert raw.shape[1] == 32
    blob = nm.Blob(); wide = len(first) > 65535
    meta = {'kind': 'prop', 'lo': lo.tolist(), 'hi': hi.tolist(), 'uv': [*ulo.tolist(), *uhi.tolist()], 'verts': len(first), 'tris': len(tri), 'at': blob.add(raw), 'wide': wide, 'idx': blob.add(tri.astype(np.uint32 if wide else np.uint16)),
            'bones': [{'name': a, 'parent': q, 'bind': [1, 0, 0, -p[0], 0, 1, 0, -p[1], 0, 0, 1, -p[2]], 'rest': [1, 0, 0, 0, *(p[k] - pivots[max(q, 0)][k] for k in range(3)), 1, 1, 1]} for a, p, q in zip(names, pivots, parents)],
            'parts': [{'surface': nm.SURFACES[k], 'first': int(np.argmax(tk == k)) * 3, 'count': int((tk == k).sum()) * 3} for k in sorted(set(tk.tolist()))]}
    os.makedirs(f'{HERE}/out', exist_ok=True); a, b = nm.write(f'{HERE}/out/{s.name}.nm', meta, blob)
    print(s.name, len(first), 'verts', len(tri), 'tris', b // 1024, 'kB', [p['surface'] for p in meta['parts']], 'lo', np.round(lo, 2).tolist(), 'hi', np.round(hi, 2).tolist())


if __name__ == '__main__':
    a = sys.argv[sys.argv.index('--') + 1:]
    bpy.ops.wm.read_homefile(use_empty=True, use_factory_startup=True)
    space = {'__name__': 'props'}; exec(compile(open(a[0]).read(), a[0], 'exec'), space)
    for name, f in space['PROPS'].items():
        if len(a) < 2 or name in a[1:]: f(write)
    bpy.ops.wm.save_as_mainfile(filepath=f'{HERE}/sets/props.blend')
