"""One function that puts the cat into a pose from a few readable numbers. (x side, s forward, z up), degrees."""
import numpy as np
from pose import R, axis, swing, FLIP
from sdf import spline
import cat_shape as S

SPINE = ['hips', 'spine.01', 'spine.02', 'spine.03', 'chest', 'neck.01', 'neck', 'head']
V = lambda *p: np.array(p, float)
LID_CLOSED = 74.0


def neutral():
    p = dict(hips_at=V(0, -0.155, 0.215), breath=0.0, jaw=0.0, lid=V(0, 0), eye=V(0, 0), ear_L=V(0, 0, 0), ear_R=V(0, 0, 0),
             tail=np.zeros((8, 2)), tail_curve=None, tail_add=np.zeros((8, 2)), blade=V(0, 0), reach_L=V(0, 0), reach_R=V(0, 0), lie=None, head_free=None, blade_k=1.0, haunch=V(0, 0), knee_out=V(0.10, 0.10), elbow_out=V(0.05, 0.05), elbow_z=V(0.10, 0.10), lean_L=V(0, 0.045, 0.016, 12, 4), world=None)
    for n in SPINE: p[n] = V(0, 0, 0)
    J = S.J
    # x, s, z of the ball of the foot; pitch of the foot; pitch of the toes; yaw
    p['FL'] = V(J['fball'][0], J['fball'][1], J['fball'][2], 0, 0, 0); p['FR'] = p['FL'] * V(-1, 1, 1, 1, 1, -1)
    p['HL'] = V(J['hball'][0], J['hball'][1], J['hball'][2], 0, 0, 0); p['HR'] = p['HL'] * V(-1, 1, 1, 1, 1, -1)
    return p


def mix(a, b, k):
    """Between two poses."""
    out = {}
    for n in a:
        if a[n] is None or b[n] is None: out[n] = b[n] if k > 0.5 else a[n]
        else: out[n] = np.asarray(a[n]) * (1 - k) + np.asarray(b[n]) * k
    return out


def along(points, lengths, start):
    """Joints with fixed distances on a smooth curve through the points."""
    P = np.array(points, float); u = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    v = np.linspace(0, u[-1], 400); C = np.stack([spline(u, P[:, i], v) for i in range(3)], 1)
    a = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))])
    want = np.cumsum(lengths); out = []
    for w in want:
        if w <= a[-1]: out.append([np.interp(w, a, C[:, i]) for i in range(3)])
        else: out.append(C[-1] + (C[-1] - C[-12]) / np.linalg.norm(C[-1] - C[-12]) * (w - a[-1]))
    return np.array(out)


def apply(r, p):
    """Poses rig r (pose.Rig). Returns how far the feet stayed away from their goals."""
    r.place('root', np.eye(3))
    r.place('hips', R(*p['hips']), p['hips_at'] * FLIP)
    for n in SPINE[1:]: r.place(n, R(*p[n]))
    G = np.eye(3) if p['lie'] is None else R(yaw=p['lie'][1]) @ R(roll=p['lie'][0])
    if p['head_free'] is not None: r.place('head', G.T @ R(*p['head_free']))
    H = r.dt('head'); W_ = p.get('world') or {}
    if p['lie'] is not None:                                   # goals given in the finished, lying pose
        lie_off = V(p['lie'][2], -p['lie'][3], p['lie'][4]); home = lambda q: G.T @ (np.asarray(q, float) * FLIP - lie_off)
        def facing(d, u):
            d, u = V(*d) * FLIP, V(*u) * FLIP; d /= np.linalg.norm(d); u = u - d * (u @ d); u /= np.linalg.norm(u); return G.T @ np.stack([np.cross(-d, u), -d, u], 1)
    r.turn('jaw', R(-p['jaw']))
    b = float(p['breath']); r.turn('belly', np.eye(3)); r.S['belly'] = (1 + 0.050 * b, 1 + 0.060 * b, 1 + 0.01 * b)
    for i, e in enumerate(('L', 'R')):
        hx = r.b['lid.' + e]['R'][:, 0]
        r.turn('lid.' + e, axis(hx, float(p['lid'][i]) * LID_CLOSED))
        r.turn('eye.' + e, R(p['eye'][0], p['eye'][1]))
        sw, back, out = p['ear_' + e]; s = 1 if e == 'L' else -1
        a = r.b['ear.' + e]['R'][:, 1]
        r.turn('ear.' + e, R(back, 0, s * out) @ axis(a, s * sw))
    miss = {}
    CD = r.dt('chest')
    for i, (e, s) in enumerate((('L', 1), ('R', -1))):
        # front leg: the shoulder blade slides and turns on the ribs
        x, f, z, pit, toe, yaw = p['F' + e]
        D = R(pit, yaw); ball = V(x, -f, z); bb = r.b
        wrist = ball - D @ (bb['hand.' + e]['t'] - bb['hand.' + e]['h'])
        sc = bb['scapula.' + e]; sh0 = r.at('scapula.' + e) + CD @ (sc['t'] - sc['h'])
        v = CD.T @ (wrist - sh0); v0 = bb['forearm.' + e]['t'] - sc['t']
        ang = np.degrees(np.arctan2(-v[1], -v[2]) - np.arctan2(-v0[1], -v0[2])); ang = np.clip(ang, -70, 80)
        d = np.linalg.norm(v); d0 = np.linalg.norm(v0)
        lift = np.clip((d0 - d) * 0.30, -0.016, 0.020) + p['blade'][i]
        rx = p['reach_' + e]; r.turn('scapula.' + e, R(0.34 * ang * float(p['blade_k'])), (0, -rx[0], lift + rx[1]))
        pole = CD @ V(s * p['elbow_out'][i], 1.0, p['elbow_z'][i])
        if e == 'L' and p['lean_L'][0] > 1e-3:                # leans on this arm: elbow and forearm lie on the ground
            w, xe, ze, inw, drop = p['lean_L']; S_ = r.at('upperarm.L') * FLIP; la, lb = bb['upperarm.L']['L'], bb['forearm.L']['L']; inw, drop = np.radians(inw), np.radians(drop)
            E_ = V(xe, S_[1] - np.sqrt(max(la * la - (S_[2] - ze) ** 2 - (S_[0] - xe) ** 2, 0.0004)), ze); wl = E_ + V(-np.sin(inw) * np.cos(drop), np.cos(inw) * np.cos(drop), -np.sin(drop)) * lb
            q = (E_ - S_) * FLIP; wrist = wrist * (1 - w) + wl * FLIP * w; pole = pole / np.linalg.norm(pole) * (1 - w) + q / np.linalg.norm(q) * w
        if 'F' + e in W_: pos, d_, u_, po = W_['F' + e]; D = facing(d_, u_); wrist = home(pos) - D @ (bb['hand.' + e]['t'] - bb['hand.' + e]['h']); pole = G.T @ (V(*po) * FLIP)
        _, m = r.limb('upperarm.' + e, 'forearm.' + e, wrist, pole); miss['F' + e] = m
        r.place('hand.' + e, D); r.place('toes_f.' + e, R(toe, yaw) if 'F' + e not in W_ else D @ R(toe))
        # hind leg
        x, f, z, pit, toe, yaw = p['H' + e]
        D = R(pit, yaw); ball = V(x, -f, z); hock = ball - D @ (bb['foot.' + e]['t'] - bb['foot.' + e]['h'])
        HD = r.dt('hips'); pole = R(0, p['hips'][1]) @ V(s * p['knee_out'][i], -1.0, 0.25)
        if 'H' + e in W_: pos, d_, u_, po = W_['H' + e]; DT_ = facing(d_, u_); D = DT_ @ R(60); hock = home(pos) - D @ (bb['foot.' + e]['t'] - bb['foot.' + e]['h']); pole = G.T @ (V(*po) * FLIP)
        _, m = r.limb('thigh.' + e, 'shin.' + e, hock, pole); miss['H' + e] = m
        h_ = float(p['haunch'][i]); r.turn('haunch.' + e, np.eye(3), (s * 0.006 * h_, 0, 0)); r.S['haunch.' + e] = (1 + 0.30 * h_, 1 + 0.12 * h_, 1 + 0.34 * h_)
        r.place('foot.' + e, D); r.place('toes_h.' + e, R(toe, yaw) if 'H' + e not in W_ else DT_ @ R(toe))
    T = [f'tail.{i:02}' for i in range(1, 9)]
    if p['tail_curve'] is not None:
        L = [r.b[n]['L'] for n in T]; r.place('tail.01', r.dt('hips')); st = r.at('tail.01') * FLIP
        C = np.array(p['tail_curve'], float)
        if 'tail' in W_: C = np.array([home(q) * FLIP for q in W_['tail']])
        J_ = along(np.concatenate([[st], C]), L, st)
        for n, q in zip(T, J_): r.aim(n, q * FLIP)
        # lively turns on top, passed on to everything behind
        add = np.eye(3); D0 = {n: r.D[n] for n in T}
        for n, (a, b_) in zip(T, p['tail_add']):
            add = R(0, b_) @ add if not a else R(0, b_) @ tilt(add @ D0[n] @ (r.b[n]['t'] - r.b[n]['h']), a) @ add
            r.D[n] = add @ D0[n]; r.H.pop(n, None)
        for n in T: r.H[n] = r.at(n)
    else:
        for n, (a, b_) in zip(T, p['tail'] + p['tail_add']): r.turn(n, R(a, b_))
    if p['lie'] is not None:                                   # lay the finished pose down
        for n in r.names: r.at(n)
        off = V(p['lie'][2], -p['lie'][3], p['lie'][4]); H_ = {n: r.at(n) for n in r.names}; D_ = {n: r.dt(n) for n in r.names}
        for n in r.names:
            if n != 'root': r.H[n] = G @ H_[n] + off; r.D[n] = G @ D_[n]
    return miss


def tilt(d, deg):
    """Raises a direction by turning about the level axis across it."""
    a = np.cross(d, (0, 0, 1.0)); n = np.linalg.norm(a)
    return np.eye(3) if n < 1e-6 else axis(a / n, deg)


# ------------------------------------------------------------------------------------------------- the key poses
def sit():
    p = neutral()
    p['hips_at'] = V(0, -0.056, 0.0575)
    for n, a in zip(SPINE, (56, 61, 55, 45, 36, 22, 7, -5)): p[n] = V(a, 0, 0)
    for e, s in (('L', 1), ('R', -1)):
        p['F' + e] = V(s * 0.0175, 0.1020 + (0.004 if s > 0 else 0), 0.012, 2, 0, s * 4)
        p['H' + e] = V(s * 0.0440, 0.0200, 0.0125, 60, 0, s * 10)
    p['knee_out'] = V(0.30, 0.30); p['elbow_out'] = V(0.03, 0.03); p['haunch'] = V(0.55, 0.55); p['reach_L'] = p['reach_R'] = V(0, -0.0065)
    p['tail_curve'] = [(0.012, -0.108, 0.018), (0.050, -0.118, 0.0140), (0.086, -0.080, 0.0135), (0.099, -0.020, 0.0130), (0.090, 0.036, 0.0125), (0.070, 0.080, 0.0120), (0.042, 0.106, 0.0115)]
    return p


def crouch():
    """On the rim of the pool: hind paws close behind the front paws, back round, nose over the water."""
    p = neutral()
    p['hips_at'] = V(0, -0.098, 0.1500)
    for n, a in zip(SPINE, (20, 10, -6, -20, -26, -20, -24, -44)): p[n] = V(a, 0, 0)
    for e, s in (('L', 1), ('R', -1)):
        p['F' + e] = V(s * 0.0240, 0.0860 if s > 0 else 0.0980, 0.012, -4, 0, s * 4)
        p['H' + e] = V(s * 0.0400, -0.0480 + (0.012 if s > 0 else 0), 0.0125, 14, 0, s * 8)
    p['knee_out'] = V(0.30, 0.30); p['elbow_out'] = V(0.12, 0.12)
    p['tail'] = np.array([(-34, 0), (-16, 3), (-2, 5), (10, 6), (16, 6), (18, 4), (18, 2), (14, 0)], float)
    return p


TOUCH = V(-0.0060, 0.2100, -0.2200)        # where the toes meet the water


def touch():
    """Lying on the rim, leaning on the left forearm, its paw over the edge; the toes of the right front paw on the water."""
    p = crouch()
    p['hips_at'] = V(0.004, -0.1120, 0.1400)
    for n, a, y in zip(SPINE, (3, -8, -19, -27, -29, -17, -22, -48), (0, 0, 2, 6, 18, 8, 0, -6)): p[n] = V(a, y, 0)
    for n, w in (('spine.02', -4), ('spine.03', -9), ('chest', -15), ('neck.01', -9), ('neck', -4)): p[n][2] = w
    p['FR'] = V(TOUCH[0], TOUCH[1] - 0.0103, TOUCH[2] + 0.0201, -18, -50, 0)
    p['FL'] = V(0.0360, 0.1500, 0.0100, -46, -64, 8)
    p['lean_L'] = V(1, 0.056, 0.0150, 16, 3)
    p['reach_R'] = V(0.008, -0.034); p['reach_L'] = V(-0.012, 0.000)
    p['elbow_out'] = V(0.12, 0.02); p['knee_out'] = V(0.30, 0.30)
    p['tail'] = np.array([(-22, 0), (-18, -4), (-6, -6), (8, -7), (18, -6), (22, -4), (22, -2), (18, 0)], float)
    return p


def sleep():
    """The cat bagel: the spine is a closed ring, the head lies on the hind legs with the chin tucked in, the tail goes round and over the nose."""
    p = neutral()
    rest = (15.6, -1, -4, -2.5, -3.3, 26.6, 41.0, 3)
    bone = (100, 72, 43, 13, -19, -58, -96, -140)              # directions along the ring, in its own plane
    p['hips_at'] = V(0, -0.098, -0.010)
    for n, a, b in zip(SPINE, bone, rest): p[n] = V(a - b, 0, 0)
    p['lie'] = V(-66, -40, -0.006, 0.0, 0.0530)
    p['head_free'] = V(-20, 72, -22)
    # x to the right, s towards the viewer, z up: place, direction of the toes, instep, where the joint points
    p['world'] = dict(HL=((0.018, 0.056, 0.026), (-0.9, 0.46, -0.05), (0, 0.3, 1), (-1, 0.5, 0.6)), HR=((0.016, 0.044, 0.010), (-0.9, 0.3, 0), (0, 0.2, 1), (-1, 0.2, 0)),
                      FL=((-0.002, 0.030, 0.034), (0.8, 0.5, -0.4), (0, 0.2, 1), (0.6, -0.45, -0.15)), FR=((0.000, 0.040, 0.018), (0.8, 0.5, -0.2), (0, 0, 1), (0.6, -0.5, -0.3)),
                      tail=[(0.110, -0.036, 0.022), (0.116, 0.008, 0.017), (0.098, 0.048, 0.017), (0.062, 0.078, 0.019), (0.020, 0.092, 0.026), (-0.022, 0.096, 0.036), (-0.058, 0.084, 0.044)])
    p['haunch'] = V(0.75, 0.2); p['breath'] = 2.6; p['tail_curve'] = [(0, 0, 0)]
    p['lid'] = V(1, 1); p['ear_L'] = V(10, -8, 4); p['ear_R'] = V(10, -8, 4); p['blade_k'] = 0.15
    return p


def stride():
    p = neutral(); p['FL'][1] += 0.10; p['FR'][1] -= 0.10; p['FR'][3] = -30; p['HL'][1] -= 0.10; p['HL'][3] = -30; p['HR'][1] += 0.10
    p['tail'][:, 0] = (-10, -6, 0, 6, 10, 12, 12, 12)
    return p
