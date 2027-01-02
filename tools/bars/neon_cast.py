"""Cars, people with umbrellas and the animals made of light for the neon progress bar. Runs in Blender,
with the models `tools/neon-art` makes, see `neon.sh`: neon_cast.py -- <folder> [car|walker|whale|manta ...]"""
import json, math, os, sys
import bpy
from mathutils import Matrix, Vector
TOOLS, NEON = os.environ['NEON_TOOLS'], os.environ['NEON_WORK']
OUT, WANT = os.path.abspath(sys.argv[sys.argv.index('--') + 1]), sys.argv[sys.argv.index('--') + 2:]


def settings(w, h):
    sc = bpy.context.scene
    p = bpy.context.preferences.addons['cycles'].preferences
    p.compute_device_type = 'OPTIX'; p.get_devices()
    for d in p.devices: d.use = d.type == 'OPTIX'
    sc.render.engine = 'CYCLES'; sc.cycles.device = 'GPU'; sc.cycles.samples = 96; sc.cycles.use_denoising = True; sc.cycles.denoiser = 'OPTIX'; sc.cycles.max_bounces = 5
    sc.render.film_transparent = True; sc.render.image_settings.color_mode = 'RGBA'
    sc.view_settings.view_transform = 'AgX'; sc.view_settings.look = 'AgX - Punchy'; sc.view_settings.exposure = .4
    sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = w, h, 100
    sc.world = sc.world or bpy.data.worlds.new('w'); sc.world.use_nodes = True
    n = sc.world.node_tree
    bg = next((q for q in n.nodes if q.type == 'BACKGROUND'), None) or n.nodes.new('ShaderNodeBackground')
    out = next((q for q in n.nodes if q.type == 'OUTPUT_WORLD'), None) or n.nodes.new('ShaderNodeOutputWorld')
    n.links.new(bg.outputs[0], out.inputs[0])
    return sc, bg


def camera(sc, middle, wide, up=8.0, side=0.0):
    """Without perspective, `wide` metres fill the width."""
    c = bpy.data.objects.new('cam', bpy.data.cameras.new('cam')); sc.collection.objects.link(c); sc.camera = c
    c.data.type, c.data.sensor_fit, c.data.ortho_scale = 'ORTHO', 'HORIZONTAL', wide
    a, e = math.radians(side), math.radians(up)
    way = Vector((math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)))
    c.location = Vector(middle) + way * 40; c.rotation_euler = (-way).to_track_quat('-Z', 'Y').to_euler(); c.data.clip_end = 200


def light(sc, at, color, power, size, to=(0, 0, .6)):
    l = bpy.data.lights.new('l', 'AREA'); l.energy, l.color, l.size = power, color, size
    o = bpy.data.objects.new('l', l); o.location = at; sc.collection.objects.link(o)
    o.rotation_euler = (Vector(to) - Vector(at)).to_track_quat('-Z', 'Y').to_euler()


def only(name, turn):
    """Everything else goes, this one looks to the right."""
    bpy.ops.wm.open_mainfile(filepath=NEON + '/sets/props.blend')
    for o in list(bpy.data.objects):
        if name not in [c.name for c in o.users_collection]: bpy.data.objects.remove(o); continue
        o.matrix_world = Matrix.Rotation(math.radians(turn), 4, 'Z') @ o.matrix_world


def cars():
    for name in ('car', 'cab', 'van'):
        only(name, 90); sc, bg = settings(480, 240); bg.inputs[0].default_value = (.12, .10, .30, 1); bg.inputs[1].default_value = .5
        for o in bpy.data.objects:
            if o.name.startswith('screen'):     # the van carries a poster
                m = bpy.data.materials.new('ad'); m.use_nodes = True; p, t = m.node_tree.nodes['Principled BSDF'], m.node_tree.nodes.new('ShaderNodeTexImage')
                t.image = bpy.data.images.load(NEON + '/tex/print.png'); g, k = m.node_tree.nodes.new('ShaderNodeTexCoord'), m.node_tree.nodes.new('ShaderNodeMapping')
                x0, y0, x1, y1 = json.load(open(TOOLS + '/print.json'))['shutter_art']
                # After the turn the length of the van is x and its height z.
                sep, com = m.node_tree.nodes.new('ShaderNodeSeparateXYZ'), m.node_tree.nodes.new('ShaderNodeCombineXYZ'); link = m.node_tree.links.new
                link(g.outputs['Generated'], sep.inputs[0]); link(sep.outputs[1], com.inputs[0]); link(sep.outputs[2], com.inputs[1]); link(com.outputs[0], k.inputs[0])
                k.inputs['Location'].default_value = (x1, y0, 0); k.inputs['Scale'].default_value = (x0 - x1, y1 - y0, 1)
                link(k.outputs[0], t.inputs[0]); link(t.outputs[0], p.inputs['Emission Color']); p.inputs['Emission Strength'].default_value = 1.1; p.inputs['Base Color'].default_value = (0, 0, 0, 1)
                o.data.materials.clear(); o.data.materials.append(m); [setattr(q, 'material_index', 0) for q in o.data.polygons]
        light(sc, (-5, -3, 5), (1, .10, .55), 520, 3); light(sc, (5, -4, 3), (.05, .55, 1), 420, 3); light(sc, (0, 1, 6), (.75, .6, 1), 420, 4); light(sc, (0, -7, .4), (.5, .3, 1), 130, 5)
        camera(sc, (0, 0, 1.15), 6.0, 9, 14); sc.render.filepath = f'{OUT}/{name}.png'; bpy.ops.render.render(write_still=True)


def walker():
    for i, c in enumerate(((1, .16, .50), (.10, .70, 1), (1, .62, .18))):
        only('walker', (62, -118, 70)[i]); sc, bg = settings(240, 360); bg.inputs[0].default_value = (.12, .10, .30, 1); bg.inputs[1].default_value = .7
        m = bpy.data.materials.new('silk'); m.use_nodes = True; p = m.node_tree.nodes['Principled BSDF']; p.inputs['Base Color'].default_value = (*c, 1); p.inputs['Emission Color'].default_value = (*c, 1); p.inputs['Emission Strength'].default_value = 1.3
        for o in bpy.data.objects:
            if o.name.startswith('umbrella.silk'): o.data.materials.clear(); o.data.materials.append(m); [setattr(q, 'material_index', 0) for q in o.data.polygons]
        light(sc, (-3, -2, 3), (1, .15, .6), 160, 2, (0, 0, 1)); light(sc, (3, -3, 2), (.1, .6, 1), 160, 2, (0, 0, 1)); light(sc, (.05, 0, 1.95), c, 14, .3, (0, 0, 0))
        camera(sc, (0, 0, 1.25), 2.0, 6); sc.render.filepath = f'{OUT}/walker{i}.png'; bpy.ops.render.render(write_still=True)


def light_animal(name, frames, wide, w, h, up, side, wire, middle=(0, 0, 0)):
    """A net of wires that glow, a bit of skin at the edges."""
    bpy.ops.wm.open_mainfile(filepath=f'{NEON}/cast/{name}.blend')
    sc, bg = settings(w, h); sc.cycles.samples = 32; bg.inputs[1].default_value = 0; sc.view_settings.look = 'AgX - Punchy'
    rig, body = bpy.data.objects['rig'], bpy.data.objects['body']
    act = next(x for x in bpy.data.actions if not x.name.startswith('_')); rig.animation_data.action = act; rig.animation_data.action_slot = act.slots[0]
    m = bpy.data.materials.new('wire'); m.use_nodes = True; n = m.node_tree; n.nodes.clear(); N, L = n.nodes.new, n.links.new
    out, e, g, ramp = N('ShaderNodeOutputMaterial'), N('ShaderNodeEmission'), N('ShaderNodeTexCoord'), N('ShaderNodeValToRGB')
    s = N('ShaderNodeSeparateXYZ'); L(g.outputs['Generated'], s.inputs[0]); L(s.outputs[2], ramp.inputs[0]); L(ramp.outputs[0], e.inputs[0]); L(e.outputs[0], out.inputs[0]); e.inputs[1].default_value = 1.7
    r = ramp.color_ramp; a, b = {'whale': ((.45, .95, 1, 1), (.10, .28, 1, 1)), 'manta': ((1, .35, .75, 1), (.35, .22, 1, 1))}[name]
    r.elements[0].position, r.elements[0].color, r.elements[1].position, r.elements[1].color = .25, a, .8, b
    c = body.copy(); c.data = body.data.copy(); sc.collection.objects.link(c); wm = c.modifiers.new('w', 'WIREFRAME'); wm.thickness = wire; wm.use_even_offset = False; c.data.materials.clear(); c.data.materials.append(m)
    # The body itself only hides the far side.
    k = bpy.data.materials.new('inside'); k.use_nodes = True; k.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = (0, 0, 0, 1); k.node_tree.nodes['Principled BSDF'].inputs['Emission Color'].default_value = (.03, .08, .4, 1); k.node_tree.nodes['Principled BSDF'].inputs['Emission Strength'].default_value = .5
    body.data.materials.clear(); body.data.materials.append(k); [setattr(p, 'material_index', 0) for p in body.data.polygons]; [setattr(p, 'material_index', 0) for p in c.data.polygons]
    camera(sc, middle, wide, up, side)
    for i in range(frames):
        sc.frame_set(1 + int(i * act.frame_end / frames)); sc.render.filepath = f'{OUT}/{name}{i}.png'; bpy.ops.render.render(write_still=True)


JOBS = {'car': cars, 'walker': walker,
        # They face -Y, so the camera stands at their left side.
        'whale': lambda: light_animal('whale', 8, 17, 680, 320, 12, -72, .055),
        'manta': lambda: light_animal('manta', 8, 7.4, 520, 360, 24, -52, .022)}
os.makedirs(OUT, exist_ok=True)
for name, job in JOBS.items():
    if not WANT or name in WANT: job()
