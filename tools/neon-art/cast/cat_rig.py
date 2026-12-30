"""Bones of the cat in Blender space. Every bone: name, parent, head, tail, direction of its z axis."""
import numpy as np
import cat_shape as S
import cat_parts as CP

y = lambda p: np.array([p[0], -p[1], p[2]], float)


def bones():
    B = []
    def add(n, p, h, t, z=(0, 0, 1)): B.append((n, p, y(h), y(t), y(z)))
    add('root', None, (0, 0, 0), (0, 0.05, 0))
    add('hips', 'root', (0, -0.155, 0.2150), (0, -0.112, 0.2270))
    chain = [('spine.01', (0, -0.112, 0.2270)), ('spine.02', (0, -0.066, 0.2265)), ('spine.03', (0, -0.020, 0.2235)), ('chest', (0, 0.026, 0.2215)),
             ('neck.01', (0, 0.086, 0.2180)), ('neck', (0, 0.126, 0.2380)), ('head', (0, 0.1600, 0.2680))]
    par = 'hips'
    for i, (n, h) in enumerate(chain):
        t = chain[i + 1][1] if i + 1 < len(chain) else (0, 0.2300, 0.2720)
        add(n, par, h, t); par = n
    add('belly', 'spine.02', (0, -0.030, 0.1950), (0, -0.030, 0.1500), (0, 1, 0))
    H = S.H0
    add('jaw', 'head', S.h(0, 1, -12), S.h(0, 34, -21))
    E = S.EAR; a = E['up'] / np.linalg.norm(E['up']); R = S.eye_frame(); c = S.H0 + S.EYE_C
    for s, e in ((1, '.L'), (-1, '.R')):
        m = np.array([s, 1, 1.0])
        b = (S.H0 + E['base'] + a * 0.008) * m
        add('ear' + e, 'head', b, b + a * m * 0.040, E['open'] * m)
        for n in ('eye', 'lid'):
            # x of these bones = hinge of the lids, towards the cat's left on both sides: turning by + closes / looks down
            f = R[:, 1] * m; hinge = R[:, 0] * m * s
            z = np.cross(y(hinge), y(f))
            B.append((n + e, 'head', y(c * m), y(c * m + f * 0.018), z))
    t = S.TAIL; par = 'hips'
    for i in range(8):
        n = f'tail.{i + 1:02}'
        h0 = (0, *t[i]) if i else (0, -0.180, 0.2270)
        add(n, par, h0, (0, *t[i + 1])); par = n
    J = S.J
    for s, e in ((1, '.L'), (-1, '.R')):
        p = lambda k: np.array(J[k]) * (s, 1, 1)
        add('scapula' + e, 'chest', np.array((0.0200 * s, 0.060, 0.2430)), p('shoulder'), (0, 1, 0))
        add('upperarm' + e, 'scapula' + e, p('shoulder'), p('elbow'), (0, 1, 0))
        add('forearm' + e, 'upperarm' + e, p('elbow'), p('wrist'), (0, 1, 0))
        add('hand' + e, 'forearm' + e, p('wrist'), p('fball'), (0, 1, 0.3))
        add('toes_f' + e, 'hand' + e, p('fball'), p('ftip'))
        add('thigh' + e, 'hips', p('hip'), p('knee'), (0, 1, 0))
        q = p('hip') * 0.45 + p('knee') * 0.55
        add('haunch' + e, 'thigh' + e, q, q + (p('knee') - p('hip')) * 0.4, (0, 1, 0))
        add('shin' + e, 'thigh' + e, p('knee'), p('hock'), (0, 1, 0))
        add('foot' + e, 'shin' + e, p('hock'), p('hball'), (0, 1, 0.3))
        add('toes_h' + e, 'foot' + e, p('hball'), p('htip'))
    return B
