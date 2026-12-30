"""How the animals look as light: glowing wires and points in the dark.  b.sh whale.blend holo.py out-name frame az el dist x,y,z thickness [w h]"""
import sys, os
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [HERE, os.path.join(HERE, 'lib')]
import bpy, look, beauty
a = sys.argv[sys.argv.index('--') + 1:]; out, fr, az, el, dist, mid, th = a[0], int(a[1]), float(a[2]), float(a[3]), float(a[4]), tuple(float(v) for v in a[5].split(',')), float(a[6]); w, h = (int(a[7]), int(a[8])) if len(a) > 8 else (1000, 560)
rg = bpy.data.objects['rig']; body = bpy.data.objects['body']; act = [x for x in bpy.data.actions if not x.name.startswith('_')][0]; rg.animation_data.action = act; rg.animation_data.action_slot = act.slots[0]; bpy.context.scene.frame_set(fr)
def mat(name, k, base):
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); N, L = nt.nodes.new, nt.links.new; o = N('ShaderNodeOutputMaterial'); e = N('ShaderNodeEmission'); t, q = N('ShaderNodeVertexColor'), N('ShaderNodeVertexColor'); t.layer_name, q.layer_name = 'tint', 'mat'
    s = N('ShaderNodeSeparateColor'); L(q.outputs[0], s.inputs[0]); f = N('ShaderNodeMath'); f.operation = 'MULTIPLY_ADD'; L(s.outputs[2], f.inputs[0]); f.inputs[1].default_value = k; f.inputs[2].default_value = base; L(t.outputs[0], e.inputs[0]); L(f.outputs[0], e.inputs[1])
    if name == 'shell':
        lw = N('ShaderNodeLayerWeight'); lw.inputs[0].default_value = 0.35; tr = N('ShaderNodeBsdfTransparent'); mx = N('ShaderNodeMixShader'); p = N('ShaderNodeMath'); p.operation = 'POWER'; p.inputs[1].default_value = 2.5; L(lw.outputs[1], p.inputs[0]); L(p.outputs[0], mx.inputs[0]); L(tr.outputs[0], mx.inputs[1]); L(e.outputs[0], mx.inputs[2]); L(mx.outputs[0], o.inputs[0])
    else: L(e.outputs[0], o.inputs[0])
    return m
c = body.copy(); c.data = body.data.copy(); bpy.context.scene.collection.objects.link(c); wm = c.modifiers.new('w', 'WIREFRAME'); wm.thickness = th; wm.use_even_offset = False; c.data.materials.clear(); c.data.materials.append(mat('lines', 3.2, 0.10)); [setattr(p, 'material_index', 0) for p in c.data.polygons]
s = mat('shell', 0.5, 0.05); body.data.materials.clear(); body.data.materials.append(s); [setattr(p, 'material_index', 0) for p in body.data.polygons]
sc = bpy.context.scene; sc.world = sc.world or bpy.data.worlds.new('w'); sc.world.use_nodes = True; sc.world.node_tree.nodes['Background'].inputs[0].default_value = (0.004, 0.003, 0.012, 1)
beauty.render(out, mid, az, el, dist, w, h, 32, lens=50)
