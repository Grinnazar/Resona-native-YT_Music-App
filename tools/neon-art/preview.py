"""blender -b --factory-startup --python preview.py -- build_x.py out.png "camx,y,z" "lookx,y,z" fov [w h samples]  or with a .blend as first argument"""
import bpy, sys, math, os
from mathutils import Vector
a = sys.argv[sys.argv.index('--') + 1:]
src, out, cam, look, fov = a[0], a[1], [float(x) for x in a[2].split(',')], [float(x) for x in a[3].split(',')], float(a[4])
w, h, spp = (int(a[5]), int(a[6]), int(a[7])) if len(a) > 7 else (1280, 720, 64)
if src.endswith('.blend'): bpy.ops.wm.open_mainfile(filepath=src)
else:
    bpy.ops.wm.read_homefile(use_empty=True, use_factory_startup=True)
    exec(compile(open(src).read(), src, 'exec'), {'__name__': '__main__'})
sc = bpy.context.scene
p = bpy.context.preferences.addons['cycles'].preferences
p.compute_device_type = 'OPTIX'; p.get_devices()
for d in p.devices: d.use = d.type == 'OPTIX'
sc.render.engine = 'CYCLES'; sc.cycles.device = 'GPU'; sc.cycles.samples = spp; sc.cycles.use_denoising = True; sc.cycles.max_bounces = 5
try: sc.cycles.denoiser = 'OPTIX'
except Exception as e: print(e)
c = bpy.data.objects.new('cam', bpy.data.cameras.new('cam')); sc.collection.objects.link(c); sc.camera = c
c.location = cam; c.rotation_euler = (Vector(look) - Vector(cam)).to_track_quat('-Z', 'Y').to_euler(); c.data.sensor_fit = 'VERTICAL'; c.data.angle_y = math.radians(fov)
sc.world = sc.world or bpy.data.worlds.new('w'); sc.world.use_nodes = True
bg = next((n for n in sc.world.node_tree.nodes if n.type == 'BACKGROUND'), None) or sc.world.node_tree.nodes.new('ShaderNodeBackground')
bg.inputs[0].default_value = (.05, .055, .16, 1); bg.inputs[1].default_value = float(os.environ.get('SKY', 1.4))
sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = w, h, 100
sc.view_settings.view_transform = 'AgX'; sc.view_settings.look = 'AgX - Punchy'; sc.view_settings.exposure = .3
sc.render.filepath = out; bpy.ops.render.render(write_still=True)
if not src.endswith('.blend') and len(a) > 8: bpy.ops.wm.save_as_mainfile(filepath=a[8])
