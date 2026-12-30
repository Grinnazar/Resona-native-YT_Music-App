import bpy, sys, math
from mathutils import Vector
a = sys.argv[sys.argv.index('--') + 1:]; out = a[0]; names = a[1].split(',')
x = 0
for c in list(bpy.data.collections):
    if c.name not in names:
        for o in c.objects: o.hide_render = True
        continue
    w = max((o.matrix_world @ Vector(b)).x for o in c.objects for b in o.bound_box)
    x += w
    for o in c.objects: o.location.x += x; o.rotation_euler.z = 0
    x += w + .6
sc = bpy.context.scene
for i, (at, col, p, sz) in enumerate((((x * .2, -7, 6), (1, .1, .55), 900, 3), ((x * .9, -5, 4), (.05, .6, 1), 900, 3), ((x * .5, 6, 7), (.6, .4, 1), 700, 5), ((x * .5, -9, 2), (1, .9, .8), 260, 6))):
    l = bpy.data.lights.new('l', 'AREA'); l.energy = p * float(a[4] if len(a) > 4 else 1); l.color = col; l.size = sz; o = bpy.data.objects.new('l', l); o.location = at; sc.collection.objects.link(o); o.rotation_euler = (Vector((x * .5, 0, 1)) - Vector(at)).to_track_quat('-Z', 'Y').to_euler()
me = bpy.data.meshes.new('f'); me.from_pydata([(-60, -60, -.0), (60, -60, 0), (60, 60, 0), (-60, 60, 0)], [], [(0, 1, 2, 3)]); f = bpy.data.objects.new('f', me); sc.collection.objects.link(f)
m = bpy.data.materials.new('f'); m.use_nodes = True; b = m.node_tree.nodes['Principled BSDF']; b.inputs['Base Color'].default_value = (.02, .02, .03, 1); b.inputs['Roughness'].default_value = .25; me.materials.append(m); f.location.z = -.02
cam = [float(v) for v in a[2].split(',')]; look = [float(v) for v in a[3].split(',')]
c = bpy.data.objects.new('cam', bpy.data.cameras.new('cam')); sc.collection.objects.link(c); sc.camera = c; c.location = (x * .5 + cam[0], cam[1], cam[2]); c.rotation_euler = (Vector((x * .5 + look[0], look[1], look[2])) - Vector(c.location)).to_track_quat('-Z', 'Y').to_euler(); c.data.angle = .75
p = bpy.context.preferences.addons['cycles'].preferences; p.compute_device_type = 'OPTIX'; p.get_devices()
for d in p.devices: d.use = d.type == 'OPTIX'
sc.render.engine = 'CYCLES'; sc.cycles.device = 'GPU'; sc.cycles.samples = 48; sc.cycles.use_denoising = True; sc.render.resolution_x, sc.render.resolution_y = 1400, 620; sc.world = sc.world or bpy.data.worlds.new('w'); sc.view_settings.look = 'AgX - Punchy'
sc.render.filepath = out; bpy.ops.render.render(write_still=True)
