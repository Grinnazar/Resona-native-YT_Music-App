"""Neon studio for judging: pink, cyan, violet, a little orange out of the dark, wet floor, Cycles on the GPU."""
import bpy, math, os
from mathutils import Vector
import look


def shader(kind):
    """Preview materials that read tint/mat, so the look is close to the engine."""
    m = bpy.data.materials.get(kind)
    if not m or m.get('look'): return
    m['look'] = 1; m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); N, L = nt.nodes.new, nt.links.new
    o = N('ShaderNodeOutputMaterial'); b = N('ShaderNodeBsdfPrincipled'); L(b.outputs[0], o.inputs[0])
    t, a = N('ShaderNodeVertexColor'), N('ShaderNodeVertexColor'); t.layer_name = 'tint'; a.layer_name = 'mat'
    s = N('ShaderNodeSeparateColor'); L(a.outputs[0], s.inputs[0])
    mul = N('ShaderNodeMix'); mul.data_type = 'RGBA'; mul.blend_type = 'MULTIPLY'; mul.inputs[0].default_value = 1
    L(t.outputs[0], mul.inputs[6]); L(t.outputs[1], mul.inputs[7]); L(mul.outputs[2], b.inputs['Base Color'])
    L(s.outputs[0], b.inputs['Roughness']); L(s.outputs[1], b.inputs['Metallic']); L(t.outputs[0], b.inputs['Emission Color'])
    k = N('ShaderNodeMath'); k.operation = 'MULTIPLY'; k.inputs[1].default_value = 9; L(s.outputs[2], k.inputs[0]); L(k.outputs[0], b.inputs['Emission Strength'])
    if kind == 'eye':
        uv = N('ShaderNodeUVMap'); uv.uv_map = 'uv'; x = N('ShaderNodeSeparateXYZ'); L(uv.outputs[0], x.inputs[0])
        def mth(op, a, b=None):
            n = N('ShaderNodeMath'); n.operation = op
            for i, v in enumerate((a, b)):
                if v is None: continue
                if isinstance(v, (int, float)): n.inputs[i].default_value = v
                else: L(v, n.inputs[i])
            return n.outputs[0]
        dx, dy = mth('SUBTRACT', x.outputs[0], 0.5), mth('SUBTRACT', x.outputs[1], 0.5)
        sl = mth('ADD', mth('POWER', mth('ABSOLUTE', mth('DIVIDE', dx, 0.055)), 1.6), mth('POWER', mth('ABSOLUTE', mth('DIVIDE', dy, 0.23)), 1.6))
        pup = mth('GREATER_THAN', sl, 1.0)
        rad = mth('SQRT', mth('ADD', mth('MULTIPLY', dx, dx), mth('MULTIPLY', dy, dy)))
        r = N('ShaderNodeValToRGB'); L(mth('MULTIPLY', rad, 2.0), r.inputs[0])
        e = r.color_ramp.elements; e[0].color = (0.62, 0.95, 0.10, 1); e[1].position = 0.70; e[1].color = (0.03, 0.10, 0.02, 1); q = e.new(0.42); q.color = (0.75, 0.62, 0.05, 1)
        mx = N('ShaderNodeMix'); mx.data_type = 'RGBA'; L(pup, mx.inputs[0]); mx.inputs[6].default_value = (0.002, 0.002, 0.002, 1); L(r.outputs[0], mx.inputs[7])
        for i in ('Base Color', 'Emission Color'): L(mx.outputs[2], b.inputs[i])
        b.inputs['Emission Strength'].default_value = 1.1; b.inputs['Roughness'].default_value = 0.04; b.inputs['Coat Weight'].default_value = 1
    if kind == 'glass':
        b.inputs['Transmission Weight'].default_value = 1; b.inputs['Roughness'].default_value = 0.08; b.inputs['IOR'].default_value = 1.12
    if kind == 'screen':
        uv = N('ShaderNodeUVMap'); uv.uv_map = 'uv'; w = N('ShaderNodeTexChecker'); w.inputs['Scale'].default_value = 8; L(uv.outputs[0], w.inputs[0])
        w.inputs['Color1'].default_value = (0.05, 0.9, 1, 1); w.inputs['Color2'].default_value = (0.9, 0.05, 0.7, 1); L(w.outputs[0], b.inputs['Emission Color']); b.inputs['Emission Strength'].default_value = 2


def studio(mid=(0, 0, 0.15), size=0.5, floor=True, key=1.0, floor_z=0.0):
    for o in [o for o in bpy.data.objects if o.name.startswith('look_l') or o.name.startswith('look_floor')]: bpy.data.objects.remove(o)
    def area(name, pos, col, power, sz):
        d = bpy.data.lights.new('look_l' + name, 'AREA'); d.energy = power * size * size * 4 * key; d.color = col; d.size = sz * size; d.shape = 'RECTANGLE'; d.size_y = sz * size * 2
        o = bpy.data.objects.new('look_l' + name, d); p = Vector(mid) + Vector(pos) * size * 2; o.location = p
        o.rotation_euler = (Vector(mid) - p).to_track_quat('-Z', 'Y').to_euler(); bpy.context.scene.collection.objects.link(o)
    area('pink', (-1.3, 0.9, 0.9), (1, 0.05, 0.55), 26, 0.8)
    area('cyan', (1.4, 0.75, 0.7), (0.03, 0.65, 1), 24, 0.8)
    area('violet', (0.1, 0.4, 2.0), (0.45, 0.16, 1), 14, 1.4)
    area('fill', (0.55, -1.9, 0.95), (0.85, 0.75, 1.0), 13.0, 1.8)
    area('orange', (-1.7, -1.1, 0.9), (1, 0.36, 0.05), 5.0, 0.7)
    sc = bpy.context.scene
    if not sc.world: sc.world = bpy.data.worlds.new('w')
    sc.world.use_nodes = True
    bg = sc.world.node_tree.nodes.get('Background')
    if bg: bg.inputs[0].default_value = (0.010, 0.006, 0.022, 1); bg.inputs[1].default_value = 1
    if floor:
        me = bpy.data.meshes.new('look_floor'); r = size * 12; me.from_pydata([(-r, -r, floor_z), (r, -r, floor_z), (r, r, floor_z), (-r, r, floor_z)], [], [(0, 1, 2, 3)])
        o = bpy.data.objects.new('look_floor', me); sc.collection.objects.link(o)
        m = bpy.data.materials.new('look_floor'); m.use_nodes = True; b = m.node_tree.nodes['Principled BSDF']; b.inputs['Base Color'].default_value = (0.012, 0.012, 0.02, 1); b.inputs['Roughness'].default_value = 0.24; me.materials.append(m)


def render(name, target, az, el, dist, w=900, h=700, samples=48, lens=70, frame=None):
    sc = bpy.context.scene
    if frame is not None: sc.frame_set(frame)
    c = look.camera(); look.aim(c, target, az, el, dist, None, lens)
    sc.render.engine = 'CYCLES'
    pr = bpy.context.preferences.addons['cycles'].preferences
    try:
        pr.compute_device_type = 'OPTIX'; pr.get_devices()
        for d in pr.devices: d.use = d.type == 'OPTIX'
        sc.cycles.device = 'GPU'
    except Exception as e: print('no gpu', e)
    sc.cycles.samples = samples; sc.cycles.use_denoising = True; sc.cycles.max_bounces = 6
    try: sc.cycles.denoiser = 'OPTIX'
    except Exception: pass
    sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = w, h, 100
    sc.view_settings.view_transform = 'AgX'
    sc.render.filepath = os.path.join(look.LOOK, name + '.png'); sc.render.image_settings.file_format = 'PNG'
    bpy.ops.render.render(write_still=True)
    if not name.startswith('_'): print('LOOK', sc.render.filepath)


def sheet(name, shots, cols=3, w=620, h=620, samples=40):
    """shots: list of (target, az, el, dist, frame); one picture look/<name>.png"""
    import subprocess
    files = []
    for i, (target, az, el, dist, frame) in enumerate(shots):
        render(f'_part{i}', target, az, el, dist, w, h, samples, frame=frame); files.append(os.path.join(look.LOOK, f'_part{i}.png'))
    out = os.path.join(look.LOOK, name + '.png')
    subprocess.run(['magick', 'montage', *files, '-tile', f'{cols}x', '-geometry', '+3+3', '-background', '#222', out], check=True)
    for f in files: os.remove(f)
    print('LOOK', out)
