"""blender -b figure.blend --python export_cast.py -- out.nm [--check]
Exports the armature `rig` with the mesh `body` and all actions, or a mesh `body` without a rig as a prop.
Vertex (32 bytes): u16 pos[3], u8 surface, u8 comb length, i8 normal[2], i8 comb[2], u16 uv[2], u8 tint[4], u8 mat[4], u8 bone[4], u8 weight[4]."""
import sys, os
import numpy as np
import bpy
from mathutils import Matrix
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nm

out = sys.argv[sys.argv.index('--') + 1]
body = bpy.data.objects['body']
rig = bpy.data.objects.get('rig')
problems = []


def color(mesh, name, default, loops, verts):
    a = mesh.color_attributes.get(name) or mesh.attributes.get(name)
    if a is None:
        if name != 'comb':
            problems.append(f'colour attribute {name} is missing')
        return np.tile(np.array(default, np.float32), (len(loops), 1))
    n = len(a.data)
    v = np.empty(n * 4, np.float32)
    a.data.foreach_get('color_srgb' if a.data_type == 'BYTE_COLOR' else 'color', v)
    v = v.reshape(-1, 4)
    return v[loops] if a.domain == 'CORNER' else v[verts]


if rig:
    for m in body.modifiers:
        if m.type == 'ARMATURE':
            m.show_viewport = False
    rig.data.pose_position = 'REST'
bpy.context.view_layer.update()
deps = bpy.context.evaluated_depsgraph_get()
mesh = bpy.data.meshes.new_from_object(body.evaluated_get(deps), preserve_all_data_layers=True, depsgraph=deps)
mesh.transform(body.matrix_world if not rig else rig.matrix_world.inverted() @ body.matrix_world)
mesh.calc_loop_triangles()
T = len(mesh.loop_triangles)
loops = np.empty(T * 3, np.int32); mesh.loop_triangles.foreach_get('loops', loops)
verts = np.empty(T * 3, np.int32); mesh.loop_triangles.foreach_get('vertices', verts)
mats = np.empty(T, np.int32); mesh.loop_triangles.foreach_get('material_index', mats)
co = np.empty(len(mesh.vertices) * 3, np.float32); mesh.vertices.foreach_get('co', co); co = co.reshape(-1, 3)
nor = np.empty(len(mesh.loops) * 3, np.float32); mesh.corner_normals.foreach_get('vector', nor); nor = nor.reshape(-1, 3)
layer = mesh.uv_layers.get('uv') or mesh.uv_layers.active
if layer:
    uv = np.empty(len(mesh.loops) * 2, np.float32); layer.uv.foreach_get('vector', uv); uv = uv.reshape(-1, 2)[loops]
else:
    problems.append('no uv map'); uv = np.zeros((T * 3, 2), np.float32)
names = [(m.name if m else 'skin') for m in mesh.materials] or ['skin']
kinds = []
for n in names:
    k = next((i for i, s in enumerate(nm.SURFACES) if n.lower().startswith(s)), None)
    if k is None:
        problems.append(f'material {n!r} is no known surface, taken as skin'); k = 0
    kinds.append(k)
kind = np.repeat(np.array(kinds, np.uint8)[np.clip(mats, 0, len(kinds) - 1)], 3)
tint, mat = color(mesh, 'tint', (0.5, 0.5, 0.5, 1), loops, verts), color(mesh, 'mat', (0.6, 0, 0, 0), loops, verts)
comb = color(mesh, 'comb', (0, 0, 0, 0), loops, verts)[:, :3]
lay = np.clip(np.linalg.norm(comb, axis=1), 0, 1)

lo, hi = co.min(0), co.max(0)
uvlo, uvhi = uv.min(0), uv.max(0)
bones, weights = np.zeros((len(co), 4), np.uint8), np.zeros((len(co), 4), np.uint8)
weights[:, 0] = 255
meta = {'kind': 'cast' if rig else 'prop', 'lo': lo.tolist(), 'hi': hi.tolist(), 'uv': [*uvlo.tolist(), *uvhi.tolist()]}
blob = nm.Blob()

if rig:
    # Parents first.
    todo, ordered = [b for b in rig.data.bones if b.parent is None], []
    while todo:
        b = todo.pop(0); ordered.append(b); todo += list(b.children)
    used = set()
    groups = [g.name for g in body.vertex_groups]
    index = {b.name: i for i, b in enumerate(ordered)}
    if len(ordered) > 60:
        problems.append(f'{len(ordered)} bones, at most 60 are possible')
    lost = 0
    for v in mesh.vertices:
        w = sorted(((g.weight, index[groups[g.group]]) for g in v.groups if groups[g.group] in index and g.weight > 1e-4), reverse=True)[:4]
        s = sum(x[0] for x in w)
        if s <= 0:
            lost += 1; continue
        q = [round(x[0] / s * 255) for x in w]
        q[0] += 255 - sum(q)
        for i, x in enumerate(w):
            bones[v.index, i], weights[v.index, i] = x[1], q[i]
    if lost:
        problems.append(f'{lost} vertices belong to no bone')

    def trs(m):
        t, q, s = m.decompose()
        return [*q, *t, *s]
    rest = {b.name: b.matrix_local for b in ordered}
    meta['bones'] = [{'name': b.name, 'parent': index[b.parent.name] if b.parent else -1,
                      'bind': [round(x, 6) for r in list(b.matrix_local.inverted())[:3] for x in r],
                      'rest': [round(x, 6) for x in trs((b.parent.matrix_local.inverted() if b.parent else Matrix()) @ b.matrix_local)]} for b in ordered]
    rig.data.pose_position = 'POSE'
    rig.animation_data_create()
    meta['clips'] = []
    scene = bpy.context.scene
    for act in sorted(bpy.data.actions, key=lambda a: a.name):
        if act.name.startswith('_'):
            continue
        rig.animation_data.action = act
        if hasattr(rig.animation_data, 'action_slot') and rig.animation_data.action_slot is None and len(act.slots):
            rig.animation_data.action_slot = act.slots[0]
        if act.use_frame_range:
            a, b = int(round(act.frame_start)), int(round(act.frame_end))
        else:
            a, b = (int(round(x)) for x in act.frame_range)
        n = b - a + 1
        q, t, s = np.empty((n, len(ordered), 4)), np.empty((n, len(ordered), 3)), np.empty((n, len(ordered), 3))
        for f in range(n):
            scene.frame_set(a + f)
            for i, bone in enumerate(ordered):
                pb = rig.pose.bones[bone.name]
                m = (pb.parent.matrix.inverted() @ pb.matrix) if pb.parent else pb.matrix
                tt, qq, ss = m.decompose()
                q[f, i], t[f, i], s[f, i] = qq, tt, ss
                if f and np.dot(q[f, i], q[f - 1, i]) < 0:
                    q[f, i] *= -1
        span = max(float(np.abs(t).max()), 1e-6)
        data = np.concatenate([np.round(q * 32767), np.round(t / span * 32767), np.round(np.clip(s, 0, 3.99) * 8192)], 2).astype(np.int16)
        # Bone after bone, frame after frame inside: that packs best.
        clip = {'name': act.name, 'frames': n, 'span': span, 'at': blob.add(data.transpose(1, 2, 0)),
                'loop': bool(act.use_cyclic) if act.use_frame_range else not act.name.startswith(('reach', 'caw', 'takeoff', 'jump')),
                'marks': {m.name: m.frame - a for m in act.pose_markers}}
        if 'speed' in act:
            clip['speed'] = float(act['speed'])
        meta['clips'].append(clip)
        step = np.linalg.norm(t[0] - t[-1], axis=1).max()
        print(f'  clip {act.name}: {n} frames, loop {clip["loop"]}, start/end differ by {step:.3f} m, marks {clip["marks"]}, speed {clip.get("speed")}')

cols = [nm.unorm16(co[verts], lo, hi), kind[:, None], nm.u8(lay)[:, None], nm.oct16(nor[loops]),
        nm.oct16(np.where(lay[:, None] > 1e-3, comb, [0, 0, 1])), nm.unorm16(uv, uvlo, uvhi), nm.u8(tint), nm.u8(mat), bones[verts], weights[verts]]
first, inverse = nm.dedupe(cols)
tri = inverse.reshape(-1, 3)
# One range of triangles for every surface.
order_t = np.argsort(kind[::3], kind='stable')
tri, tk = tri[order_t], kind[::3][order_t]
tri, old = nm.order(tri, len(first))
first = first[old]
raw = np.concatenate([np.ascontiguousarray(c[first]).view(np.uint8).reshape(len(first), -1) for c in cols], 1)
assert raw.shape[1] == 32, raw.shape
wide = len(first) > 65535
meta.update(verts=len(first), tris=len(tri), at=blob.add(raw), wide=wide, idx=blob.add(tri.astype(np.uint32 if wide else np.uint16)),
            parts=[{'surface': nm.SURFACES[k], 'first': int(np.argmax(tk == k)) * 3, 'count': int((tk == k).sum()) * 3} for k in sorted(set(tk.tolist()))])
raw_size, size = nm.write(out, meta, blob)
print(f'{out}: {len(first)} vertices, {len(tri)} triangles, {len(meta.get("bones", []))} bones, {raw_size // 1024} kB, packed {size // 1024} kB; parts', [(p['surface'], p['count'] // 3) for p in meta['parts']])
for p in problems:
    print('  PROBLEM:', p)
print('OK' if not problems else 'NOT CLEAN')
