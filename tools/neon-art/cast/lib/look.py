"""Quick pictures with Workbench: clay, silhouettes, contact sheets. Everything lands in cast/look."""
import bpy, math, os, subprocess, tempfile, shutil
from mathutils import Vector, Matrix

CAST = os.environ['NEON_WORK'] + '/cast'
LOOK = os.path.join(CAST, 'look')


def camera():
    c = bpy.data.objects.get('look_cam')
    if not c:
        c = bpy.data.objects.new('look_cam', bpy.data.cameras.new('look_cam')); bpy.context.scene.collection.objects.link(c)
    bpy.context.scene.camera = c
    return c


def aim(c, target, az, el, dist, size=None, lens=70):
    """az 0 = from the front (camera at -Y), 90 = the figure's left side seen from +X."""
    a, e = math.radians(az), math.radians(el)
    d = Vector((math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)))
    c.location = Vector(target) + d * dist
    c.rotation_euler = (-d).to_track_quat('-Z', 'Y').to_euler()
    c.data.clip_start = 0.005; c.data.clip_end = 100
    if size:
        c.data.type = 'ORTHO'; c.data.ortho_scale = size
    else:
        c.data.type = 'PERSP'; c.data.lens = lens


def workbench(w, h, black=False, color='MATERIAL', cavity=True, bg=None):
    sc = bpy.context.scene
    sc.render.engine = 'BLENDER_WORKBENCH'
    sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = w, h, 100
    sc.render.image_settings.file_format = 'PNG'
    sc.view_settings.view_transform = 'Standard'
    s = sc.display.shading
    if black:
        s.light = 'FLAT'; s.color_type = 'SINGLE'; s.single_color = (0, 0, 0); s.show_cavity = False
    else:
        s.light = 'STUDIO'; s.studio_light = 'paint.sl' if 'paint.sl' in [x.name for x in bpy.context.preferences.studio_lights] else 'Default'
        s.color_type = 'SINGLE' if color == 'CLAY' else color
        s.single_color = (0.62, 0.58, 0.56)
        s.show_cavity = cavity; s.cavity_type = 'BOTH'
        s.show_shadows = False
    sc.display.render_aa = '16' if black is False else '16'
    if not sc.world:
        sc.world = bpy.data.worlds.new('w')
    sc.world.use_nodes = False if hasattr(sc.world, 'use_nodes') else None
    sc.world.color = bg or ((1, 1, 1) if black else (0.055, 0.055, 0.065))
    s.background_type = 'WORLD'


def shots(name, jobs, cols, w=420, h=420, black=False, color='CLAY', cavity=True, bg=None, gap=3):
    """jobs: list of (frame or None, target, az, el, dist, ortho size or None); writes look/<name>.png"""
    tmp = tempfile.mkdtemp(dir=LOOK, prefix='.t')
    workbench(w, h, black, color, cavity, bg)
    c = camera(); sc = bpy.context.scene; files = []
    for i, (f, target, az, el, dist, size) in enumerate(jobs):
        if f is not None: sc.frame_set(f)
        aim(c, target, az, el, dist, size)
        sc.render.filepath = os.path.join(tmp, f'{i:03}.png')
        bpy.ops.render.render(write_still=True); files.append(sc.render.filepath)
    out = os.path.join(LOOK, name + '.png')
    subprocess.run(['magick', 'montage', *files, '-tile', f'{cols}x', '-geometry', f'+{gap}+{gap}', '-background', '#777' if black else '#1c1c22', out], check=True)
    shutil.rmtree(tmp)
    print('LOOK', out)
    return out


def wire(ob, name, jobs, cols, w=600, h=480):
    """Same pictures with the triangle edges drawn over them."""
    c = ob.copy(); c.data = ob.data.copy(); c.name = 'look_wire'; bpy.context.scene.collection.objects.link(c)
    c.modifiers.clear(); m = c.modifiers.new('w', 'WIREFRAME'); m.thickness = 0.0005; m.use_replace = True; m.offset = 1
    c.data.materials.clear(); k = bpy.data.materials.new('look_wire'); k.diffuse_color = (0.02, 0.02, 0.05, 1); c.data.materials.append(k)
    for p in c.data.polygons: p.material_index = 0
    shots(name, jobs, cols, w, h, color='MATERIAL'); bpy.data.objects.remove(c)
