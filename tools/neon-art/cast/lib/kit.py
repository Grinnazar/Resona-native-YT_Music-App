"""Shared workshop: meshes from arrays, decimating with weights, ambient occlusion, armatures, skin weights, attributes, saving."""
import bpy, math, numpy as np
from mathutils import Vector, Matrix, Quaternion
from mathutils.bvhtree import BVHTree


def Y(p):
    """x side, s forward, z up -> Blender (forward is -Y)."""
    p = np.asarray(p, float)
    return p * np.array([1, -1, 1])


def make(name, P, F, smooth=True):
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(p) for p in np.asarray(P, float)], [], [tuple(int(i) for i in f if i >= 0) for f in F])
    if smooth: me.shade_smooth()
    me.update()
    ob = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(ob)
    return ob


def arrays(me):
    P = np.empty(len(me.vertices) * 3, np.float32); me.vertices.foreach_get('co', P)
    N = np.empty(len(me.vertices) * 3, np.float32); me.vertex_normals.foreach_get('vector', N)
    me.calc_loop_triangles()
    T = np.empty(len(me.loop_triangles) * 3, np.int32); me.loop_triangles.foreach_get('vertices', T)
    return P.reshape(-1, 3).astype(float), N.reshape(-1, 3).astype(float), T.reshape(-1, 3)


def only(ob):
    for o in bpy.context.selected_objects: o.select_set(False)
    ob.select_set(True); bpy.context.view_layer.objects.active = ob


def apply_mods(ob):
    only(ob)
    for m in list(ob.modifiers): bpy.ops.object.modifier_apply(modifier=m.name)


def decimate(ob, tris, keep=None, strength=1.0, symmetry=False):
    """keep: 0..1 per vertex, 1 = hold on to the detail."""
    n = sum(len(p.vertices) - 2 for p in ob.data.polygons)
    m = ob.modifiers.new('dec', 'DECIMATE'); m.ratio = min(1, tris / n)
    m.use_symmetry = symmetry; m.symmetry_axis = 'X'
    if keep is not None:
        g = ob.vertex_groups.new(name='_keep')
        k = np.clip(np.asarray(keep), 0, 1)
        for lvl in np.unique(np.round(k * 20)):
            g.add(np.nonzero(np.round(k * 20) == lvl)[0].tolist(), float(lvl / 20), 'REPLACE')
        m.vertex_group = '_keep'; m.invert_vertex_group = True; m.vertex_group_factor = strength
    apply_mods(ob)
    if keep is not None: ob.vertex_groups.remove(ob.vertex_groups['_keep'])


def tree(ob):
    P, _, T = arrays(ob.data)
    return BVHTree.FromPolygons(P.tolist(), T.tolist())


def occlusion(P, N, bvh, dist, rays=48, seed=1, eps=0.0006):
    """Open sky per point: 1 = free, 0 = closed in."""
    rng = np.random.default_rng(seed)
    i = np.arange(rays) + 0.5; phi = i * 2.399963; r = np.sqrt(i / rays)
    H = np.stack([r * np.cos(phi), r * np.sin(phi), np.sqrt(1 - r * r)], 1)         # cosine weighted
    out = np.empty(len(P))
    for k in range(len(P)):
        n = N[k] / (np.linalg.norm(N[k]) or 1); a = np.array([0, 0, 1.0]) if abs(n[2]) < 0.9 else np.array([1.0, 0, 0])
        t = np.cross(a, n); t /= np.linalg.norm(t); b = np.cross(n, t); D = H @ np.stack([t, b, n])
        o = Vector(P[k] + n * eps); s = 0.0
        for d in D:
            hit = bvh.ray_cast(o, Vector(d), dist)
            if hit[0] is not None: s += 1 - min(hit[3] / dist, 1) ** 0.7
        out[k] = 1 - s / rays
    return out


def neighbours(n, T):
    e = np.concatenate([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]); e = np.concatenate([e, e[:, ::-1]])
    e = np.unique(e, axis=0)
    return e


def smooth(V, E, times=2, amount=0.5, mask=None):
    """Average over the mesh edges; V (n,) or (n, k)."""
    V = np.array(V, float); flat = V.ndim == 1
    if flat: V = V[:, None]
    deg = np.bincount(E[:, 0], minlength=len(V)).astype(float)[:, None].clip(1)
    for _ in range(times):
        S = np.zeros_like(V); np.add.at(S, E[:, 0], V[E[:, 1]])
        W = V * (1 - amount) + S / deg * amount
        V = W if mask is None else np.where(mask[:, None], W, V)
    return V[:, 0] if flat else V


def rig(bones, name='rig'):
    """bones: list of (name, parent, head, tail, z axis) in Blender space, parents first."""
    ar = bpy.data.armatures.new(name); ob = bpy.data.objects.new(name, ar); bpy.context.scene.collection.objects.link(ob)
    only(ob); bpy.ops.object.mode_set(mode='EDIT')
    for n, p, h, t, z in bones:
        b = ar.edit_bones.new(n); b.head, b.tail = Vector(h), Vector(t); b.align_roll(Vector(z))
        if p: b.parent = ar.edit_bones[p]
    bpy.ops.object.mode_set(mode='OBJECT')
    ar.display_type = 'STICK'
    return ob


def heat(body, rg, bones):
    """Blender's bone heat for the named bones; gives (vertices, bones)."""
    for b in rg.data.bones: b.use_deform = b.name in bones
    for o in bpy.context.selected_objects: o.select_set(False)
    body.select_set(True); rg.select_set(True); bpy.context.view_layer.objects.active = rg
    bpy.ops.object.parent_set(type='ARMATURE_AUTO')
    W = np.zeros((len(body.data.vertices), len(bones)))
    ix = {g.index: bones.index(g.name) for g in body.vertex_groups if g.name in bones}
    for v in body.data.vertices:
        for g in v.groups:
            if g.group in ix: W[v.index, ix[g.group]] = g.weight
    body.vertex_groups.clear(); body.parent = None
    for m in list(body.modifiers): body.modifiers.remove(m)
    for b in rg.data.bones: b.use_deform = True
    bad = (W.sum(1) < 1e-4).sum()
    if bad: print('HEAT: vertices without weight', bad)
    return W


def set_weights(ob, names, W, limit=4):
    W = np.array(W); order = np.argsort(-W, 1)[:, :limit]
    M = np.zeros_like(W); np.put_along_axis(M, order, np.take_along_axis(W, order, 1), 1)
    M[M < 0.004] = 0; M /= np.maximum(M.sum(1, keepdims=True), 1e-9)
    for i, n in enumerate(names):
        idx = np.nonzero(M[:, i] > 0)[0]
        if not len(idx): continue
        g = ob.vertex_groups.get(n) or ob.vertex_groups.new(name=n)
        for j in idx: g.add([int(j)], float(M[j, i]), 'REPLACE')
    return M


def rigid(ob, bone):
    g = ob.vertex_groups.new(name=bone); g.add(list(range(len(ob.data.vertices))), 1.0, 'REPLACE')


def paint(ob, tint=None, mat=None, comb=None):
    """Point attributes; tint in sRGB with occlusion as alpha, single value or one per vertex."""
    me = ob.data; n = len(me.vertices)
    for name, v, kind, prop in (('tint', tint, 'BYTE_COLOR', 'color_srgb'), ('mat', mat, 'FLOAT_COLOR', 'color'), ('comb', comb, 'FLOAT_COLOR', 'color')):
        v = np.asarray(v if v is not None else (0, 0, 0, 0), float)
        if v.ndim == 1: v = np.tile(v, (n, 1))
        if v.shape[1] == 3: v = np.concatenate([v, np.ones((n, 1))], 1)
        a = me.color_attributes.get(name) or me.color_attributes.new(name, kind, 'POINT')
        a.data.foreach_set(prop, v.astype(np.float32).reshape(-1))


def surface(name, color=(0.5, 0.5, 0.5, 1)):
    m = bpy.data.materials.get(name)
    if not m:
        m = bpy.data.materials.new(name); m.diffuse_color = color
    return m


def uv_from(ob, uv=None):
    """uv per vertex, or an even automatic unwrap."""
    me = ob.data
    l = me.uv_layers.get('uv') or me.uv_layers.new(name='uv')
    if uv is not None:
        vi = np.empty(len(me.loops), np.int32); me.loops.foreach_get('vertex_index', vi)
        l.data.foreach_set('uv', np.asarray(uv, np.float32)[vi].reshape(-1)); return
    only(ob); bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.002)
    bpy.ops.object.mode_set(mode='OBJECT')


def join(obs, name='body'):
    only(obs[0])
    for o in obs[1:]: o.select_set(True)
    bpy.ops.object.join(); obs[0].name = name; obs[0].data.name = name
    return obs[0]


def bind(body, rg):
    body.parent = rg; m = body.modifiers.new('rig', 'ARMATURE'); m.object = rg


def count(ob):
    return sum(len(p.vertices) - 2 for p in ob.data.polygons)


def step(x, a, b):
    t = np.clip((np.asarray(x, float) - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def unfold(rg, names, W, P, T, poses, region, rounds=40, limit=0.45, amount=0.5):
    """Bends the skin into the given poses (functions that pose a pose.Rig) and relaxes the weights wherever triangles fold over."""
    import pose
    E = neighbours(len(P), T); R_ = []
    for f in poses:
        r = pose.Rig(rg); f(r); R_.append((np.stack([r.dt(n) for n in names]), np.stack([r.at(n) - r.dt(n) @ r.b[n]['h'] for n in names])))
    nrm = lambda X: np.cross(X[T[:, 1]] - X[T[:, 0]], X[T[:, 2]] - X[T[:, 0]])
    n0 = nrm(P); n0 /= np.linalg.norm(n0, axis=1, keepdims=True) + 1e-15
    for k in range(rounds):
        bad = np.zeros(len(T), bool)
        for D, h in R_:
            Q = np.einsum('vb,bij,vj->vi', W, D, P) + W @ h
            n1 = nrm(Q); n1 /= np.linalg.norm(n1, axis=1, keepdims=True) + 1e-15
            e = np.einsum('fb,bij,fj->fi', W[T].mean(1), D, n0); e /= np.linalg.norm(e, axis=1, keepdims=True) + 1e-15
            bad |= (e * n1).sum(1) < limit
        m = np.zeros(len(P), bool); m[T[bad].reshape(-1)] = True; m &= region
        if k == 0: first = int(m.sum())
        if not m.any(): break
        ring = np.zeros(len(P), bool); ring[E[m[E[:, 0]], 1]] = True; ring &= region
        W = smooth(W, E, 1, amount, mask=ring | m); W /= W.sum(1, keepdims=True)
    print(f'unfold: {first} vertices in folds, {int(m.sum())} left after {k + 1} rounds')
    return W


def beautify(ob, high, rounds=5, pull=0.35):
    """Better triangles after decimating: flips long diagonals, slides vertices to the middle of their neighbours on the true surface."""
    import bmesh
    bvh = tree(high); bm = bmesh.new(); bm.from_mesh(ob.data)
    for k in range(rounds):
        bm.edges.ensure_lookup_table(); todo = []
        for e in bm.edges:
            if len(e.link_faces) != 2 or e.calc_length() < 0.0022: continue
            f, g = e.link_faces
            if len(f.verts) != 3 or len(g.verts) != 3 or f.normal.dot(g.normal) < 0.80: continue
            a, b = e.verts; c = next(v for v in f.verts if v not in e.verts); d = next(v for v in g.verts if v not in e.verts)
            if (a.co - c.co).angle(b.co - c.co, 0) + (a.co - d.co).angle(b.co - d.co, 0) > math.pi * 1.03: todo.append(e)
        seen = set(); pick = []
        for e in sorted(todo, key=lambda e: -e.calc_length()):
            fs = {f.index for f in e.link_faces}
            if fs & seen: continue
            seen |= fs; pick.append(e)
        flipped = 0
        for e in pick:
            if e.is_valid:
                fs = list(e.link_faces); n0 = (fs[0].normal + fs[1].normal).normalized()
                try: q = bmesh.utils.edge_rotate(e, True)
                except Exception: continue
                if q is None: continue
                flipped += 1
                for f in q.link_faces: f.normal_update()
                if any(f.normal.dot(n0) < 0.5 for f in q.link_faces):
                    try: bmesh.utils.edge_rotate(q, True)
                    except Exception: pass
        bm.normal_update()
        new = {}
        for v in bm.verts:
            if v.is_boundary or not v.link_edges: continue
            m = sum((e.other_vert(v).co for e in v.link_edges), Vector()) / len(v.link_edges); n = v.normal; mv = m - v.co; mv -= n * mv.dot(n)
            hit = bvh.find_nearest(v.co + mv * pull)
            if hit[0] is not None and hit[1].dot(n) * (1 if hit[1].dot(n) > 0 else -1) > 0.7 and (hit[0] - v.co).length < 0.004: new[v] = hit[0]
        for v, c in new.items():
            old = v.co.copy(); before = [(f, f.normal.copy()) for f in v.link_faces]; v.co = c
            for f, n in before:
                f.normal_update()
                if f.normal.dot(n) < 0.55:
                    v.co = old
                    for g, _ in before: g.normal_update()
                    break
        bm.normal_update()
    bm.to_mesh(ob.data); bm.free(); ob.data.update(); print('beautify: last round flipped', flipped)


def mend(ob, high, rounds=14, limit=0.25):
    """Irons out the few triangles that lie folded after decimating: their corners relax and go back onto the sculpt."""
    bvh = tree(high); me = ob.data
    for r in range(rounds):
        P, N, T = arrays(me); E = neighbours(len(P), T)
        S = smooth(N, E, 3, 0.6); S /= np.linalg.norm(S, axis=1, keepdims=True) + 1e-9
        fn = np.cross(P[T[:, 1]] - P[T[:, 0]], P[T[:, 2]] - P[T[:, 0]]); fn /= np.linalg.norm(fn, axis=1, keepdims=True) + 1e-15
        bad = np.nonzero((fn * S[T].mean(1)).sum(1) < limit)[0]
        if not len(bad): break
        m = np.zeros(len(P), bool); m[T[bad].reshape(-1)] = True
        Q = smooth(P, E, 2, 0.6, mask=m)
        for i in np.nonzero(m)[0]:
            c, n, _, d = bvh.find_nearest(Q[i])
            if c is not None and d < 0.004: P[i] = c
            else: P[i] = Q[i]
        me.vertices.foreach_set('co', P.astype(np.float32).reshape(-1)); me.update()
    print('mend: folded', len(bad), 'after', r + 1, 'rounds'); return len(bad)
