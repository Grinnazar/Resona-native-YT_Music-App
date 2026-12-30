"""Real hair curves from the mat/comb attributes: only for judging pictures, never exported."""
import bpy, numpy as np


def grow(body, longest, n=90000, seed=3, radius=0.00012, name='look_fur'):
    old = bpy.data.objects.get(name)
    if old: bpy.data.objects.remove(old)
    me0 = body.data; me0.calc_loop_triangles()
    T = np.empty(len(me0.loop_triangles) * 3, np.int32); me0.loop_triangles.foreach_get('vertices', T); T = T.reshape(-1, 3)
    M = np.empty(len(me0.loop_triangles), np.int32); me0.loop_triangles.foreach_get('material_index', M)
    fur = [i for i, m in enumerate(me0.materials) if m.name.startswith('fur')]
    T = T[np.isin(M, fur)]
    P0 = np.empty(len(me0.vertices) * 3, np.float32); me0.vertices.foreach_get('co', P0); P0 = P0.reshape(-1, 3)
    g = lambda a, p: (lambda v: (me0.color_attributes[a].data.foreach_get(p, v), v.reshape(-1, 4))[1])(np.empty(len(me0.vertices) * 4, np.float32))
    mat, comb, tint = g('mat', 'color'), g('comb', 'color')[:, :3], g('tint', 'color_srgb')
    dg = bpy.context.evaluated_depsgraph_get(); ev = body.evaluated_get(dg); me = ev.to_mesh()
    P = np.empty(len(me.vertices) * 3, np.float32); me.vertices.foreach_get('co', P); P = P.reshape(-1, 3)
    N = np.empty(len(me.vertices) * 3, np.float32); me.vertex_normals.foreach_get('vector', N); N = N.reshape(-1, 3)
    ev.to_mesh_clear()
    rng = np.random.default_rng(seed)
    a, b, c = P0[T[:, 0]], P0[T[:, 1]], P0[T[:, 2]]
    ln = mat[T][:, :, 3].mean(1)
    area = np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2 * (ln > 0.01) * (1.6 - ln)
    t = rng.choice(len(T), n, p=area / area.sum()); u = rng.random((n, 2)); f = u.sum(1) > 1; u[f] = 1 - u[f]
    w = np.stack([1 - u.sum(1), u[:, 0], u[:, 1]], 1).astype(np.float32); V = T[t]
    mix = lambda A: (A[V] * w[:, :, None]).sum(1)
    root, nor = mix(P), mix(N); nor /= np.linalg.norm(nor, axis=1, keepdims=True) + 1e-9
    cb = mix(comb); lay = np.linalg.norm(cb, axis=1, keepdims=True)
    # carry the comb direction over to the posed surface
    e1, e2 = b[t] - a[t], c[t] - a[t]; d11, d12, d22 = (e1 * e1).sum(1), (e1 * e2).sum(1), (e2 * e2).sum(1)
    k1, k2 = (cb * e1).sum(1), (cb * e2).sum(1); det = d11 * d22 - d12 ** 2 + 1e-20
    x, y = (d22 * k1 - d12 * k2) / det, (d11 * k2 - d12 * k1) / det
    pe1, pe2 = P[V[:, 1]] - P[V[:, 0]], P[V[:, 2]] - P[V[:, 0]]
    dirn = pe1 * x[:, None] + pe2 * y[:, None]; dirn /= np.linalg.norm(dirn, axis=1, keepdims=True) + 1e-9
    L = mix(mat)[:, 3:4] * longest * (0.7 + 0.5 * rng.random((n, 1)))
    jit = rng.normal(0, 0.16, (n, 3))
    lay = np.clip(lay, 0, 0.96)
    d0 = nor * np.sqrt(1 - (lay * 0.8) ** 2) + dirn * lay * 0.8 + jit * 0.5; d1 = nor * (1 - lay) * 0.8 + dirn * (0.35 + lay) + jit
    for d in (d0, d1): d /= np.linalg.norm(d, axis=1, keepdims=True)
    p0 = root - nor * 0.0004; p1 = root + d0 * L * 0.36; p2 = p1 + (d0 + d1) / 2 * L * 0.34; p3 = p2 + d1 * L * 0.32
    C = np.stack([p0, p1, p2, p3], 1).reshape(-1, 3)
    hc = bpy.data.hair_curves.new(name); hc.add_curves([4] * n)
    hc.attributes['position'].data.foreach_set('vector', C.astype(np.float32).reshape(-1))
    r = hc.attributes.get('radius') or hc.attributes.new('radius', 'FLOAT', 'POINT')
    r.data.foreach_set('value', np.tile(np.array([1, .85, .55, .12], np.float32) * radius, n))
    col = hc.attributes.new('tint', 'FLOAT_COLOR', 'CURVE'); t4 = mix(tint); t4[:, :3] = np.clip(t4[:, :3], 0, 1) ** 2.2 * (0.35 + 0.65 * t4[:, 3:4]) * (0.75 + 0.5 * rng.random((n, 1)))
    col.data.foreach_set('color', t4.astype(np.float32).reshape(-1))
    ob = bpy.data.objects.new(name, hc); bpy.context.scene.collection.objects.link(ob); ob.matrix_world = body.matrix_world
    m = bpy.data.materials.get(name) or bpy.data.materials.new(name)
    m.use_nodes = True; nt = m.node_tree; nt.nodes.clear()
    o = nt.nodes.new('ShaderNodeOutputMaterial'); h = nt.nodes.new('ShaderNodeBsdfHairPrincipled'); at = nt.nodes.new('ShaderNodeAttribute'); at.attribute_name = 'tint'
    h.parametrization = 'COLOR'; h.inputs['Roughness'].default_value = 0.28; h.inputs['Radial Roughness'].default_value = 0.45
    nt.links.new(at.outputs['Color'], h.inputs['Color']); nt.links.new(h.outputs[0], o.inputs[0])
    hc.materials.append(m)
    return ob
