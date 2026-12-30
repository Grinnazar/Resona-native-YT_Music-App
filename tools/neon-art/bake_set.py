"""Bakes the light of a place, one picture per lamp group, and packs it for the app.
./bake.sh x [side samples]"""
import bpy, sys, json, math, os, time
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
HERE, TOOLS = os.environ['NEON_WORK'], os.environ['NEON_TOOLS']
sys.path.insert(0, TOOLS)
import nm, kit
a = sys.argv[sys.argv.index('--') + 1:]
name, side, spp = a[0], int(a[1]) if len(a) > 1 else 1024, int(a[2]) if len(a) > 2 else 256
T0 = time.time(); say = lambda *t: print(f'[{time.time() - T0:5.1f}]', *t, flush=True)
if os.environ.get('BUILD'):
    bpy.ops.wm.read_homefile(use_empty=True, use_factory_startup=True)
    src = f'{TOOLS}/build_{name}.py'; exec(compile(open(src).read(), src, 'exec'), {'__name__': '__main__'})
    bpy.ops.wm.save_as_mainfile(filepath=f'{HERE}/sets/{name}.blend')
sc = bpy.context.scene
col = bpy.data.collections[name]
marks = json.loads(col['marks'])
eyes = np.array(marks.get('eye', [[0, -10, 2]]), float)
if not marks.get('no_mirror'): eyes = np.concatenate([eyes, eyes * [1, 1, -1]])

# ------------------------------------------------------------------ all shapes as plain arrays
P, FACES = [], []   # corner positions per face; (corners, normals, material, print uv, smooth, object)
bvh_v, bvh_f = [], []
for o in col.objects:
    if o.type != 'MESH' or o.name.startswith('x_'): continue
    me = o.data; v = np.empty(len(me.vertices) * 3, np.float32); me.vertices.foreach_get('co', v); v = v.reshape(-1, 3)
    cn = np.empty(len(me.loops) * 3, np.float32); me.corner_normals.foreach_get('vector', cn); cn = cn.reshape(-1, 3)
    uv = np.empty(len(me.loops) * 2, np.float32); me.uv_layers['print'].uv.foreach_get('vector', uv); uv = uv.reshape(-1, 2)
    base = len(bvh_v); bvh_v += v.tolist()
    for p in me.polygons:
        m = me.materials[p.material_index]; l = list(p.loop_indices); vi = list(p.vertices)
        FACES.append((v[vi], cn[l], m, uv[l], p.use_smooth, o.name, np.array(p.normal[:]), p.area)); 
        if not int(m['flags']) & kit.F_GLASS: bvh_f.append([base + i for i in vi])
say(name, len(FACES), 'faces')
tree = BVHTree.FromPolygons(bvh_v, bvh_f)
gold = [Vector((math.sqrt(1 - z * z) * math.cos(i * 2.39996), math.sqrt(1 - z * z) * math.sin(i * 2.39996), z)) for i, z in enumerate(np.linspace(.06, .97, 14))]

def seen(c, n, area):
    d = eyes - c.mean(0)
    if not (d @ n > -.02 * np.linalg.norm(d, axis=1)).any(): return False
    N = Vector(n); up = Vector((0, 0, 1)) if abs(n[2]) < .9 else Vector((1, 0, 0)); t = N.cross(up).normalized(); b = N.cross(t)
    mid = c.mean(0); pts = [mid] + ([mid + (q - mid) * k for q in c for k in (.55, .93)] if area > .02 else [])
    for p in pts:
        o = Vector(p) + N * .003; bad = 0
        for g in gold:
            q = (t * g.x + b * g.y + N * g.z)
            h = tree.ray_cast(o, q)
            if h[0] is not None and h[1].dot(q) > 0: bad += 1
            elif h[0] is not None and h[3] < .006: bad += 1
        if bad < len(gold) * .8: return True
    return False

keep, turned = [], 0
for i, f in enumerate(FACES):
    if seen(f[0].astype(float), f[6], f[7]): keep.append(f)
    elif seen(f[0].astype(float), -f[6], f[7]):
        # Built inside out: turn it round.
        f = (f[0][::-1].copy(), -f[1][::-1], f[2], f[3][::-1].copy(), f[4], f[5], -f[6], f[7]); FACES[i] = f; keep.append(f); turned += 1
say(turned, 'turned round')
say(len(keep), 'can be seen')

# ------------------------------------------------------------------ which get a place in the light map
def rect(f):
    c, n = f[0].astype(float), f[6]
    e = [c[(i + 1) % len(c)] - c[i] for i in range(len(c))]; u = max(e, key=np.linalg.norm); u = u / max(np.linalg.norm(u), 1e-9); w = np.cross(n, u)
    q = np.stack([c @ u, c @ w], 1); lo = q.min(0); return q - lo, q.max(0) - lo
mapped, plain = [], []
for f in keep:
    m = f[2]
    if len(f[0]) == 4 and not f[4] and not float(m['power']) and not int(m['flags']) & kit.F_GLASS:
        q, s = rect(f)
        if min(s) >= .05 and (max(s) > .7 or min(s) > .2) and f[7] > .8 * s[0] * s[1]:
            near = max(1.0, float(np.min(np.linalg.norm(eyes[:, None] - f[0][None], axis=2))))
            mapped.append((f, q, s, min(1.0, 9.0 / near) * float(marks.get('density', {}).get(f[5], 1) if isinstance(marks.get('density'), dict) else 1))); continue
    plain.append(f)
def pack(px):
    items = [(max(2, round(s[1] * px * k)) + 1, max(2, round(s[0] * px * k)) + 1, i) for i, (_, _, s, k) in enumerate(mapped)]
    items.sort(reverse=True); x = y = row = 0; out = {}
    for h, w, i in items:
        if w > side: w = side
        if x + w > side: x, y, row = 0, y + row, 0
        if y + h > side: return None
        out[i] = (x, y, w - 1, h - 1); x += w; row = max(row, h)
    return out
lo, hi = 2.0, 400.0
for _ in range(18):
    mid = (lo * hi) ** .5
    if pack(mid): lo = mid
    else: hi = mid
spots = pack(lo) or {}
say(len(mapped), 'mapped,', len(plain), 'by corner,', f'{100 / lo:.1f} cm per dot')

# ------------------------------------------------------------------ bake
probes = []
for x0, y0, z0, x1, y1, z1, nx, ny, nz in marks.get('probe_box', []):
    probes += [(x, y, z) for z in np.linspace(z0, z1, int(nz)) for y in np.linspace(y0, y1, int(ny)) for x in np.linspace(x0, x1, int(nx))]
SIX = np.array([(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)], float)
mats = {}
def bake_mat(m):
    k = (round(float(m['power']), 2), int(m['group']), round(sum(kit.lin(m['tint'])) / 3 * .8, 2), int(m['flags']) & kit.F_PRINT)
    if k not in mats:
        n = bpy.data.materials.new('b'); n.use_nodes = True; t = n.node_tree; t.nodes.clear()
        out, bs, em, ad, im = t.nodes.new('ShaderNodeOutputMaterial'), t.nodes.new('ShaderNodeBsdfDiffuse'), t.nodes.new('ShaderNodeEmission'), t.nodes.new('ShaderNodeAddShader'), t.nodes.new('ShaderNodeTexImage')
        g = min(.8, max(.06, k[2] if not k[3] else .3)); bs.inputs[0].default_value = (g, g, g, 1); em.name = 'em'; em.inputs[1].default_value = 0
        t.links.new(bs.outputs[0], ad.inputs[0]); t.links.new(em.outputs[0], ad.inputs[1]); t.links.new(ad.outputs[0], out.inputs[0]); im.image = image; t.nodes.active = im; im.select = True
        n['pw'] = k[0] * kit.LIGHT * (.42 if k[3] else 1); n['gr'] = k[1]; mats[k] = n
    return mats[k]
image = bpy.data.images.new('light', side, side, float_buffer=True)
def build(nm_, faces, uvs=None):
    v, f, idx, ms = [], [], [], []
    for x in faces:
        b = len(v); v += x[0].tolist(); f.append(tuple(range(b, b + len(x[0])))); m = bake_mat(x[2])
        if m not in ms: ms.append(m)
        idx.append(ms.index(m))
    me = bpy.data.meshes.new(nm_); me.from_pydata(v, [], f)
    for m in ms: me.materials.append(m)
    me.polygons.foreach_set('material_index', idx)
    l = me.uv_layers.new(name='bake')
    if uvs is not None: l.uv.foreach_set('vector', np.array(uvs, np.float32).reshape(-1))
    me.update(); o = bpy.data.objects.new(nm_, me); sc.collection.objects.link(o); return o
uvs, inner = [], []
for i, (f, q, s, k) in enumerate(mapped):
    x, y, w, h = spots[i]; r = q / np.maximum(s, 1e-9)
    uvs += ((r * [w, h] + [x, y]) / side).tolist(); inner.append((r * [w - 1, h - 1] + [x + .5, y + .5]) / side)
glass = [f for f in plain if int(f[2]['flags']) & kit.F_GLASS]
solid = [f for f in plain if not int(f[2]['flags']) & kit.F_GLASS]
O1 = build('b_mapped', [m[0] for m in mapped], uvs)
O2 = build('b_plain', solid)
say('built')
# Faces nobody sees still throw shadows and light: the first objects stay in the scene, slightly smaller faces do not matter.
grey = {}
for o in list(col.objects):
    if o.type != 'MESH': continue
    if any(int(m['flags']) & kit.F_GLASS for m in o.data.materials): o.hide_render = True; continue
    if o.name.startswith('x_'):
        for i, m in enumerate(o.data.materials): o.data.materials[i] = bake_mat(m)
        if o.name.startswith('x_sun'): o.hide_render = True
    else: o.hide_render = True
kept = {id(k) for k in keep}
hidden = [f for f in FACES if id(f) not in kept and not int(f[2]['flags']) & kit.F_GLASS]
if hidden: build('hidden', hidden)
if glass: 
    O4 = build('b_glass', glass); O4.visible_shadow = O4.visible_diffuse = O4.visible_glossy = False
if probes:
    pv, pf = [], []
    for p in probes:
        for d in SIX:
            u = np.roll(d, 1); w = np.cross(d, u); b = len(pv); c = np.array(p) + d * .012; pv += [(c + (i * u + j * w) * .012).tolist() for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))]; pf.append((b, b + 1, b + 2, b + 3))
    me = bpy.data.meshes.new('probes'); me.from_pydata(pv, [], pf); me.materials.append(bake_mat(kit.mat())); me.uv_layers.new(name='bake'); me.update()
    O3 = bpy.data.objects.new('b_probes', me); sc.collection.objects.link(O3); O3.visible_shadow = O3.visible_diffuse = O3.visible_glossy = False
p = bpy.context.preferences.addons['cycles'].preferences; p.compute_device_type = 'OPTIX'; p.get_devices()
for d in p.devices: d.use = d.type == 'OPTIX'
sc.render.engine = 'CYCLES'; sc.cycles.device = 'GPU'; sc.cycles.samples = spp; sc.cycles.max_bounces = 4; sc.cycles.diffuse_bounces = 4; sc.cycles.use_denoising = False; sc.cycles.sample_clamp_indirect = 8
b = sc.render.bake; b.use_pass_direct = b.use_pass_indirect = True; b.use_pass_color = False; b.margin = 0; b.use_clear = True
sc.world = bpy.data.worlds.new('w'); sc.world.use_nodes = True
bg = next((n for n in sc.world.node_tree.nodes if n.type == 'BACKGROUND'), None) or sc.world.node_tree.nodes.new('ShaderNodeBackground')
wo = next((n for n in sc.world.node_tree.nodes if n.type == 'OUTPUT_WORLD'), None) or sc.world.node_tree.nodes.new('ShaderNodeOutputWorld'); sc.world.node_tree.links.new(bg.outputs[0], wo.inputs[0])
SKY = float(marks.get('sky', [[1.0]])[0][0])
light = np.zeros((9, side, side), np.float32); corners = {}; say('scene')
def go(o, target):
    for q in bpy.context.selected_objects: q.select_set(False)
    o.select_set(True); bpy.context.view_layer.objects.active = o
    bpy.ops.object.bake(type='DIFFUSE', target=target)
def colours(o):
    at = o.data.color_attributes['light']; c = np.empty(len(o.data.loops) * 4, np.float32); at.data.foreach_get('color', c); return c.reshape(-1, 4)[:, :3].copy()
flat = [o for o in (O2, bpy.data.objects.get('b_glass'), bpy.data.objects.get('b_probes')) if o]
for o in flat:
    o.data.color_attributes.new('light', 'FLOAT_COLOR', 'CORNER'); o.data.color_attributes.active_color = o.data.color_attributes['light']
used = {int(m['gr']) for m in mats.values() if m['pw'] > 0} | {7}
for k in range(3):
    if not used & {3 * k, 3 * k + 1, 3 * k + 2}: continue
    for m in mats.values():
        e = m.node_tree.nodes['em']; g = m['gr']; on = g // 3 == k and m['pw'] > 0
        e.inputs[1].default_value = m['pw'] if on else 0; e.inputs[0].default_value = (g % 3 == 0, g % 3 == 1, g % 3 == 2, 1)
    bg.inputs[0].default_value = (0, 1, 0, 1); bg.inputs[1].default_value = SKY if k == 2 else 0
    go(O1, 'IMAGE_TEXTURES')
    px = np.empty(side * side * 4, np.float32); image.pixels.foreach_get(px); light[3 * k:3 * k + 3] = px.reshape(side, side, 4)[:, :, :3].transpose(2, 0, 1)
    say('map', k)
    for o in flat:
        go(o, 'VERTEX_COLORS'); corners.setdefault(o.name, np.zeros((len(o.data.loops), 9), np.float32))[:, 3 * k:3 * k + 3] = colours(o)
    say('pass', k)

# The morning: up to three heights of the sun, baked together as red, green and blue light.
SUNS = marks.get('suns', []); suns = np.zeros((3, side, side), np.float32); dawn = {}
if SUNS:
    for m in mats.values(): m.node_tree.nodes['em'].inputs[1].default_value = 0
    bg.inputs[1].default_value = 0
    for i, d in enumerate(SUNS):
        l = bpy.data.lights.new('sun', 'SUN'); l.energy = 3; l.angle = math.radians(1.2); l.color = tuple(float(j == i) for j in range(3))
        o = bpy.data.objects.new('sun', l); o.rotation_euler = Vector(d).to_track_quat('Z', 'Y').to_euler(); sc.collection.objects.link(o)
    for o in col.objects:
        if o.name.startswith('x_sun'): o.hide_render = False
    go(O1, 'IMAGE_TEXTURES'); px = np.empty(side * side * 4, np.float32); image.pixels.foreach_get(px); suns = px.reshape(side, side, 4)[:, :, :3].transpose(2, 0, 1).copy()
    for o in flat:
        go(o, 'VERTEX_COLORS'); dawn[o.name] = colours(o)
    say('suns')

# ------------------------------------------------------------------ smooth the grain inside each patch, fill the gaps
light = np.concatenate([light[:8], suns])
for i, (x, y, w, h) in spots.items():
    p = light[:, y:y + h, x:x + w].copy()
    if min(w, h) >= 3:
        q = np.pad(p, ((0, 0), (2, 2), (2, 2)), 'edge'); num = np.zeros_like(p); den = np.zeros_like(p); lum = np.sqrt(np.maximum(p, 0))
        s = lum.mean(axis=(1, 2), keepdims=True) * .16 + 1e-4
        for dy in range(-2, 3):
            for dx in range(-2, 3):
                r = q[:, 2 + dy:2 + dy + h, 2 + dx:2 + dx + w]; g = np.exp(-(dx * dx + dy * dy) / 3.0 - ((np.sqrt(np.maximum(r, 0)) - lum) / s) ** 2); num += r * g; den += g
        p = num / den
    light[:, y:y + h, x:x + w] = p
    if x + w < side: light[:, y:y + h, x + w] = p[:, :, -1]
    if y + h < side: light[:, y + h, x:min(side, x + w + 1)] = np.pad(p[:, -1], ((0, 0), (0, 1)), 'edge')[:, :min(side, x + w + 1) - x]
suns = light[8:]; light = light[:8]
vl = corners['b_plain'][:, :8]
scale = np.array([max(1e-3, float(np.percentile(np.concatenate([light[g][light[g] > 0].ravel(), vl[:, g]]) if (light[g] > 0).any() else vl[:, g], 99.7))) for g in range(8)])
enc = lambda v, g: np.cbrt(np.clip(v / scale[g], 0, 1))
sheet = np.concatenate([np.concatenate([enc(light[g], g) for g in r], 1) for r in ((0, 1, 2, 3), (4, 5, 6, 7))], 0)
bright = float(np.percentile(suns[suns > 0], 99.5)) if SUNS else 1.0
if SUNS: sheet = np.concatenate([sheet, np.concatenate([np.cbrt(np.clip(q / bright, 0, 1)) for q in suns] + [np.zeros((side, side), np.float32)], 1)], 0); say('sun', bright)
def first(ob, i):
    # Small things only know when the sun gets to them: 1 is never.
    if ob not in dawn: return 1.0
    l = dawn[ob][i] / bright; return 0.0 if l[0] > .12 else .35 if l[1] > .12 else .7 if l[2] > .12 else 1.0
os.makedirs(f'{HERE}/out', exist_ok=True); np.save(f'{HERE}/tmp/{name}.light.npy', (sheet * 255 + .5).astype(np.uint8))

# ------------------------------------------------------------------ write it
out = {'pos': [], 'n': [], 'lay': [], 'gr': [], 'aux': [], 'fl': [], 'luv': [], 'puv': [], 'tint': [], 'rg': [], 'vl': []}; tri = []
def put(f, luv, li):
    c, cn, m, uv, sm, ob, n, ar = f; b = len(out['pos']); k = len(c); pw = float(m['power'])
    out['pos'] += c.tolist(); out['n'] += cn.tolist(); out['lay'] += [int(m['layer'])] * k; out['gr'] += [int(m['group']) if pw else 255] * k; out['aux'] += [int(m['aux'])] * k
    out['fl'] += [int(m['flags'])] * k; out['luv'] += luv; out['puv'] += uv.tolist(); out['tint'] += [list(m['tint'])] * k; out['rg'] += [min(1, math.sqrt(pw / 64)) if pw else min(1, float(m['rough']) / 2)] * k; out['vl'] += li
    if k == 3: tri.append((b, b + 1, b + 2))
    elif k == 4:
        tri.extend([(b, b + 1, b + 2), (b, b + 2, b + 3)] if np.linalg.norm(c[0] - c[2]) <= np.linalg.norm(c[1] - c[3]) + 1e-5 else [(b, b + 1, b + 3), (b + 1, b + 2, b + 3)])
    else:
        from mathutils.geometry import tessellate_polygon
        tri.extend([(b + x, b + y, b + z) if Vector(c[y] - c[x]).cross(Vector(c[z] - c[x])).dot(Vector(n)) > 0 else (b + x, b + z, b + y) for x, y, z in tessellate_polygon([[Vector(q) for q in c]])])
at = 0
for i, (f, *_r) in enumerate(mapped): put(f, inner[i].tolist(), [[0] * 8] * 4)
split0 = len(tri)
for f in solid:
    k = len(f[0]); put(f, [[1, first('b_plain', at + j)] for j in range(k)], [[float(enc(corners['b_plain'][at + j, g], g)) for g in range(8)] for j in range(k)]); at += k
split1 = len(tri); at = 0
for f in glass:
    k = len(f[0]); put(f, [[1, 1]] * k, [[float(enc(corners['b_glass'][at + j, g], g)) for g in range(8)] for j in range(k)]); at += k
pos = np.array(out['pos'], np.float64); lo, hi = pos.min(0) - 1e-3, pos.max(0) + 1e-3
u16 = lambda v: np.clip(np.round(np.asarray(v, float) * 65535), 0, 65535).astype('<u2'); U8 = lambda v: np.clip(np.round(np.asarray(v, float) * 255), 0, 255).astype('u1')
rec = np.zeros(len(pos), np.dtype([('p', '<u2', 3), ('lay', 'u1'), ('gr', 'u1'), ('n', 'i1', 2), ('aux', 'u1'), ('fl', 'u1'), ('luv', '<u2', 2), ('puv', '<u2', 2), ('tint', 'u1', 3), ('rg', 'u1'), ('vl', 'u1', 8)]))
rec['p'] = u16((pos - lo) / (hi - lo)); rec['lay'] = out['lay']; rec['gr'] = out['gr']; rec['n'] = nm.oct16(np.array(out['n'], float)); rec['aux'] = out['aux']; rec['fl'] = out['fl']; rec['luv'] = u16(out['luv']); rec['puv'] = u16(out['puv']); rec['tint'] = U8(out['tint']); rec['rg'] = U8(out['rg']); rec['vl'] = U8(out['vl'])
assert rec.dtype.itemsize == 32
T = np.array(tri, np.int64); un, inv = np.unique(rec, return_inverse=True); T = inv.reshape(-1)[T]
good = (T[:, 0] != T[:, 1]) & (T[:, 1] != T[:, 2]) & (T[:, 0] != T[:, 2]); cut = int(good[:split1].sum()); T = T[good]
# Lamps: every lit object as a line with a colour, for shine and for the glow in the air.
lamps = {}
for f in FACES:
    m = f[2]
    if float(m['power']): lamps.setdefault((f[5], int(m['group']), int(m['aux']), tuple(m['tint']), int(m['flags']) & 1), []).append((f[0].mean(0), f[7], float(m['power']), f[3].mean(0), f[6]))
pr = bpy.data.images.get('print.png'); PX = np.empty(pr.size[0] * pr.size[1] * 4, np.float32) if pr else None
if pr: pr.pixels.foreach_get(PX); PX = PX.reshape(pr.size[1], pr.size[0], 4)
lit = []
for (ob, g, ax, tint, pf), l in lamps.items():
    # Things that share a name but stand apart are lamps of their own.
    q = np.array([x[0] for x in l]); w = np.array([x[1] for x in l]); left = list(range(len(l)))
    groups = []
    while left:
        s = [left.pop(0)]; i = 0
        while i < len(s) and left:
            d = np.linalg.norm(q[left] - q[s[i]], axis=1); r = max(.35, math.sqrt(w[s[i]]) * .8); near = [left[j] for j in np.nonzero(d < r)[0]]; s += near; left = [j for j in left if j not in set(near)]; i += 1
        groups.append(s)
    for s in groups:
        c = np.average(q[s], 0, w[s] + 1e-9); d = q[s] - c; e, ev = np.linalg.eigh((d * w[s][:, None]).T @ d / max(w[s].sum(), 1e-9)); half = ev[:, 2] * math.sqrt(max(e[2], 0)) * 1.6; wide = math.sqrt(max(e[1], 0)) * 1.6
        rgb = np.array(kit.lin(tint))
        if pf and pr is not None:
            k = [PX[min(pr.size[1] - 1, int(l[j][3][1] * pr.size[1])), min(pr.size[0] - 1, int(l[j][3][0] * pr.size[0])), :3] for j in s[:400]]; rgb = np.mean(k, 0) + .02
        nn = np.mean([l[j][4] for j in s], 0)
        lit.append({'at': [round(float(v), 3) for v in c], 'half': [round(float(v), 3) for v in half], 'wide': round(float(wide), 3), 'group': g, 'aux': ax, 'rgb': [round(float(v), 3) for v in rgb], 'flux': round(float(w[s].sum() * l[s[0]][2]), 3), 'face': [round(float(v), 2) for v in nn]})
lit.sort(key=lambda x: -x['flux'])
B = nm.Blob(); 
pb = []
if probes: c = corners['b_probes'][:, :8].reshape(len(probes), 6, 4, 8).mean(2); pb = np.stack([enc(c[:, :, g], g) for g in range(8)], 2)
info = {'kind': 'set', 'name': name, 'lo': lo.tolist(), 'hi': hi.tolist(), 'scale': scale.tolist(), 'side': side, 'marks': {k: v for k, v in marks.items() if k not in ('density', 'suns')}, 'lamps': lit[:160], 'verts': len(un), 'tris': len(T), 'solid': cut, 'probes': len(probes)}
info['at'] = B.add(un.tobytes()); info['idx'] = B.add(T.astype('<u4').tobytes()); info['wide'] = 4
if probes: info['probe_at'] = B.add(U8(pb).tobytes())
nm.write(f'{HERE}/out/{name}.set', info, B)
say(name, 'verts', len(un), 'tris', len(T), 'lamps', len(lit), 'set', os.path.getsize(f'{HERE}/out/{name}.set') // 1024, 'kB; scale', np.round(scale, 2).tolist())
