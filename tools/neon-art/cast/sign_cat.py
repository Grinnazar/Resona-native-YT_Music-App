"""Takes the side view of the real rigged cat as landmarks for the neon drawings.  b.sh cat.blend sign_cat.py -> signs_cat.json"""
import sys, os, json
WORK = os.environ['NEON_WORK'] + '/cast'; HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [HERE, os.path.join(HERE, 'lib')]
import bpy, numpy as np, pose, cat_pose as C, cat_shape as S
from mathutils.kdtree import KDTree
V = C.V
rg = bpy.data.objects['rig']; body = bpy.data.objects['body']; me = body.data
h = lambda x, f, u: tuple(S.h(x, f, u))
FRONT = [(.0325, .124, .176), (.034, .090, .140), (.034, .076, .108), (.031, .0775, .072), (.029, .079, .038), (.029, .094, .021), (.029, .1085, .009), (.029, .100, .001), (.029, .078, .002), (.029, .0605, .034), (.030, .0595, .062), (.033, .050, .094), (.0365, .037, .130)]
HIND = [(.036, -.082, .176), (.0395, -.0785, .134), (.037, -.113, .098), (.0345, -.160, .056), (.0345, -.158, .036), (.0345, -.141, .022), (.0345, -.1255, .009), (.0345, -.136, .001), (.0345, -.160, .002), (.0343, -.177, .036), (.034, -.193, .068), (.035, -.176, .096), (.030, -.178, .130), (.022, -.192, .168), (.012, -.199, .200)]
LINES = {
    'back': [h(0, 24, -25), h(0, 33, -24.5), h(0, 41, -14), h(0, 46, -2), h(0, 33, 9), h(0, 18, 24), h(6, 6, 32)],
    'ear': [(S.EAR['base'] + S.H0 + np.array(d)).tolist() for d in ((0.004, 0.016, 0.008), (0.0205, -0.0055, 0.0560), (0.006, -0.019, 0.004))],
    'spine': [(0, .160, .2885), (0, .112, .2660), (0, .070, .2550), (0, .020, .2480), (0, -.040, .2455), (0, -.100, .2500), (0, -.150, .2465), (0, -.184, .2350)],
    'throat': [h(0, 14, -26), (0, .172, .243), (0, .156, .216), (0, .147, .194), (0, .136, .164)],
    'belly': [(.0365, .036, .128), (0, .000, .1215), (0, -.035, .1285), (0, -.070, .138), (.010, -.100, .150)],
    'front': FRONT, 'hind': HIND, 'front_far': [(-a, b, c) for a, b, c in FRONT[2:-1]], 'hind_far': [(-a, b, c) for a, b, c in HIND[2:-3]],
    'eye': [h(17, 24, 4), h(17, 21, 9), h(18, 15, 10), h(19, 11, 7), h(18, 15, 2), h(17, 21, 1)],
    'pad': [h(9, 38, -9), h(9, 38, -14)], 'nose': [h(0, 45, 1), h(3, 44, -4)],
    'tail0': [(0, -.186, .228)],
}
P0 = np.empty(len(me.vertices) * 3, np.float32); me.vertices.foreach_get('co', P0); P0 = P0.reshape(-1, 3)
kd = KDTree(len(P0)); [kd.insert(p, i) for i, p in enumerate(P0)]; kd.balance()
near = {k: [[j for _, j, _ in kd.find_n((x, -s, z), 3)] for x, s, z in v] for k, v in LINES.items()}


def grab():
    ev = body.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh(); P = np.empty(len(ev.vertices) * 3, np.float32); ev.vertices.foreach_get('co', P); P = P.reshape(-1, 3)
    out = {k: [[float(P[j][:, 1].mean()), float(P[j][:, 2].mean())] for j in v] for k, v in near.items()}
    d = rg.pose.bones['hips'].matrix @ rg.data.bones['hips'].matrix_local.inverted(); u = d.to_3x3() @ __import__('mathutils').Vector((0, 1, 0)); out['tail_dir'] = float(np.degrees(np.arctan2(u.z, u.y))); return out


def show(p):
    r = pose.Rig(rg); miss = C.apply(r, p); print({k: round(v * 1000) for k, v in miss.items()})
    for n in r.names:
        pb = rg.pose.bones[n]; pb.rotation_mode = 'QUATERNION'; pb.location, pb.rotation_quaternion, pb.scale = r.basis(n)
    bpy.context.view_layer.update(); return grab()


res = {'walk': [], 'jump': []}
act = bpy.data.actions['walk']; rg.animation_data.action = act; rg.animation_data.action_slot = act.slots[0]
for f in (1, 5, 9, 13, 17, 21): bpy.context.scene.frame_set(f); res['walk'].append(grab())
rg.animation_data.action = None


def jump(hips, sp, FL, FR, HL, HR, knee=0.1):
    p = C.neutral(); p['hips_at'] = V(0, *hips)
    for n, a in zip(C.SPINE, sp): p[n] = V(a, 0, 0)
    for k, v in (('FL', FL), ('FR', FR), ('HL', HL), ('HR', HR)): p[k] = V(p[k][0], *v, 0)
    p['knee_out'] = V(knee, knee); return p


#            hips (s, z)      hips .01 .02 .03 chest neck neck head      front near / far (s, z, foot, toes)      hind near / far
res['jump'].append(show(jump((-0.150, 0.186), (6, -2, -12, -20, -24, 2, 10, 14), (0.150, 0.012, 2, 0), (0.105, 0.012, 0, 0), (-0.105, 0.012, 24, 0), (-0.135, 0.012, 18, 0))))
res['jump'].append(show(jump((-0.050, 0.262), (46, 44, 40, 36, 34, 38, 30, 6), (0.262, 0.330, -30, -56), (0.225, 0.268, -60, -92), (-0.200, 0.020, -34, 0), (-0.238, 0.026, -52, -8))))
res['jump'].append(show(jump((0.120, 0.450), (12, 6, 0, -5, -10, 6, 12, 2), (0.560, 0.395, 24, 20), (0.520, 0.330, 6, 0), (-0.130, 0.420, -112, -128), (-0.105, 0.365, -100, -118))))
res['jump'].append(show(jump((0.330, 0.330), (-30, -36, -44, -48, -44, -16, -6, -6), (0.560, 0.012, 4, 0), (0.510, 0.012, 0, 0), (0.340, 0.150, 30, 8), (0.290, 0.170, 10, -10))))
json.dump(res, open(os.path.join(WORK, 'signs_cat.json'), 'w'))
