"""The cat's life: sit, crouch, reach, sleep, walk.   b.sh cat_model.blend cat_anim.py [action ...] -> cat.blend"""
import sys, os
WORK = os.environ['NEON_WORK'] + '/cast'; HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [HERE, os.path.join(HERE, 'lib')]
import bpy, numpy as np
import pose, cat_pose as C
from pose import Track, ease, bump, bake
from cat_pose import V, SPINE

FPS = 30
TAU = 2 * np.pi


def breathe(t, period):
    """In quickly, out slowly, a short rest."""
    x = (t / period) % 1
    return ease(x, 0.0, 0.38) * (1 - ease(x, 0.42, 0.88))


def flick(t, t0, k=1.0):
    """Ear twitch: a very fast turn back and a softer return, then a small second one."""
    a = bump(t, t0, t0 + 0.20, 0.30); b = bump(t, t0 + 0.24, t0 + 0.42, 0.35) * 0.45
    return (a + b) * k


def blink(t, t0, close, hold, open_):
    return ease(t, t0, t0 + close) * (1 - ease(t, t0 + close + hold, t0 + close + hold + open_))


# ---------------------------------------------------------------------------------------------------------------- sit
SIT = 6.0


def sit(r, t, f):
    p = C.sit(); b = breathe(t, SIT / 2); p['breath'] = b
    yaw = Track([(0, 0), (1.45, 0), (1.95, 31), (2.5, 33), (3.35, 32), (4.0, 1.5), (4.35, 0), (6, 0)])(t)
    pit = Track([(0, -5), (1.45, -5), (1.70, -8.5), (2.05, -4), (2.6, -3), (3.35, -3), (3.65, -7.5), (4.15, -5), (6, -5)])(t)
    roll = Track([(0, 0), (1.55, 0), (2.1, 4.5), (3.35, 4), (4.1, 0), (6, 0)])(t)
    eyaw = Track([(0, 0), (1.36, 0), (1.50, 15), (1.95, 3), (2.75, 2), (2.86, 9), (3.18, 9), (3.28, -13), (3.95, 0), (6, 0)])(t)
    p['head'] = V(pit - 0.8 * b, yaw, roll); p['neck'] = p['neck'] + V(0.8 * b, yaw * 0.62, roll * 0.5); p['neck.01'] = p['neck.01'] + V(1.0 * b, yaw * 0.30, 0)
    p['chest'] = p['chest'] + V(0.7 * b, yaw * 0.07, 0); p['spine.03'] = p['spine.03'] + V(0.5 * b, yaw * 0.03, 0)
    p['eye'] = V(0, eyaw)
    p['hips_at'] = p['hips_at'] + V(0.0016 * np.sin(TAU * t / SIT), 0, 0)
    fl, fr = flick(t, 2.72, 0.35), flick(t, 0.62)
    look = ease(t, 1.5, 1.9) * (1 - ease(t, 3.4, 4.0))
    p['ear_L'] = V(6 * look + 10 * fl, -4 * fl, 0); p['ear_R'] = V(30 * fr - 14 * look, -14 * fr, 5 * fr)
    lid = 0.03 + 0.97 * max(blink(t, 1.50, 0.09, 0.03, 0.17), blink(t, 4.62, 0.42, 0.16, 0.62)) ** 1.0
    p['lid'] = V(lid, lid)
    # only the end of the tail lives: it lifts, thinks, lies down again
    k = bump(t, 0.25, 1.65, 0.38); m = bump(t, 2.35, 4.05, 0.45); q = np.sin(TAU * (t - 2.35) / 0.85) * bump(t, 2.5, 4.0, 0.5)
    add = np.zeros((8, 2)); add[5] = (7 * k + 6 * m, 3 * q); add[6] = (16 * k + 15 * m, 10 * k + 13 * q); add[7] = (22 * k + 24 * m, 16 * k + 20 * np.sin(TAU * (t - 2.50) / 0.85) * bump(t, 2.6, 4.2, 0.5))
    p['tail_add'] = add
    return C.apply(r, p)


# ------------------------------------------------------------------------------------------------------------- crouch
CROUCH = 3.0


def crouch_pose(t):
    p = C.crouch(); b = breathe(t, CROUCH / 2); w = TAU * t / CROUCH
    p['breath'] = 0.8 * b
    p['hips_at'] = p['hips_at'] + V(0.0020 * np.sin(w), 0.0015 * np.sin(w + 0.8), 0.0012 * np.sin(2 * w))
    p['head'] = p['head'] + V(1.2 * np.sin(w + 0.5) - 0.6 * b, 2.0 * np.sin(w - 0.4), 1.2 * np.sin(w + 1.0)); p['neck'] = p['neck'] + V(0.5 * np.sin(w), 1.2 * np.sin(w - 0.2), 0)
    add = np.zeros((8, 2))
    for i in range(8): add[i] = (1.0 * np.sin(w - 0.5 * i), (1.0 + 1.1 * i) * np.sin(w - 0.55 * i))
    p['tail_add'] = add; p['lid'] = V(0.03, 0.03)
    return p


def crouch(r, t, f):
    p = crouch_pose(t); e = flick(t, 1.85, 0.8) if t > 1 else 0
    p['ear_L'] = V(26 * e, -12 * e, 4 * e)
    return C.apply(r, p)


# -------------------------------------------------------------------------------------------------------------- reach
REACH, TAP = 4.6, 1.97


def reach(r, t, f):
    base = crouch_pose((t / REACH) * CROUCH if t < REACH else 0)
    k = ease(t, 0, 0.35) * (1 - ease(t, REACH - 0.4, REACH))
    T = C.touch(); lean = Track([(0, 0), (0.26, -0.05), (1.10, 0.93), (1.45, 0.96), (TAP, 1.0), (TAP + 0.10, 1.0), (TAP + 0.30, 0.86), (2.75, 0.84), (3.50, 0.04), (3.85, 0.0), (REACH, 0)])(t)
    p = C.mix(base, T, 0); L = float(np.clip(lean, -0.1, 1.05))
    for n in SPINE + ['hips_at', 'knee_out', 'tail', 'reach_L', 'elbow_out', 'elbow_z', 'lean_L']: p[n] = np.asarray(base[n]) * (1 - L) + np.asarray(T[n]) * L
    # left forearm slides over the edge while the chest goes down, and comes back first
    lf, lo_ = C.crouch()['FL'], T['FL']
    p['FL'] = Track([(0, lf), (0.40, lf), (0.66, lf * 0.45 + lo_ * 0.55 + V(0, 0, 0.016, 20, 20, 0)), (0.98, lo_), (2.72, lo_), (3.02, lf * 0.5 + lo_ * 0.5 + V(0, 0, 0.018, 16, 10, 0)), (3.30, lf), (REACH, lf)])(t)
    # the paw has its own way: lift, wait, search down, tap, jump back, shake, put down
    rest, hit = C.crouch()['FR'], T['FR']
    hang = V(-0.0190, 0.1440, 0.0330, -56, -62, 0); wait = V(-0.0150, 0.1700, -0.0330, -36, -40, 0); shy = V(-0.0150, 0.1600, 0.0020, -50, -58, 0); near = hit + V(0, -0.004, 0.032, -8, 12, 0)
    back = V(-0.0190, 0.1580, 0.0180, -62, -78, 0)
    keys = [(0, rest), (0.72, rest), (0.80, rest + V(0, 0.004, 0.006, -16, 0, 0)), (1.08, hang), (1.32, wait), (1.50, shy), (1.82, near), (TAP, hit), (TAP + 0.10, hit),
            (TAP + 0.16, hit + V(0, -0.010, 0.026, -16, -18, 0)), (TAP + 0.36, back), (2.90, back + V(0, 0.002, 0.004, 6, 10, 0)), (3.12, back + V(0, -0.030, 0.012, 14, 26, 0)), (3.48, rest + V(0, 0.002, 0.006, -6, -8, 0)), (3.58, rest), (REACH, rest)]
    a = Track(keys)(t)
    s = ease(t, 2.36, 2.44) * (1 - ease(t, 2.74, 2.96)); w = TAU * 8.5 * (t - 2.36)          # shaking the drops off
    a = a + V(0.0050 * np.sin(w) * s, 0, 0.0030 * np.cos(w) * s, 30 * np.sin(w) * s, 34 * np.sin(w - 0.9) * s, 12 * np.sin(w + 0.5) * s)
    p['FR'] = a
    ext = np.clip(Track([(0, 0), (1.10, 0.0), (1.32, 0.35), (1.50, 0.15), (TAP, 1), (TAP + 0.10, 1), (TAP + 0.36, 0), (REACH, 0)])(t), 0, 1); p['reach_R'] = np.asarray(T['reach_R']) * ext
    air = ease(t, 0.75, 1.0) * (1 - ease(t, 3.3, 3.5)) * (1 - 0.8 * L)
    p['hips_at'] = p['hips_at'] + V(0.007 * air, 0, 0)                                          # weight over the left front leg
    p['chest'][2] += 4 * air; p['spine.03'][2] += 2 * air
    # head: follows the paw with the nose, jumps back at the splash, then wonders
    start = Track([(0, 0), (TAP + 0.06, 0), (TAP + 0.24, 1), (2.75, 0.7), (3.3, 0), (REACH, 0)])(t)
    tiltk = Track([(0, 0), (0.5, 0), (0.95, -7), (1.30, 5), (TAP, 3), (2.4, 0), (3.30, 0), (3.62, 13), (4.05, 13), (REACH, 0)])(t)
    peer = Track([(0, 0), (0.45, 4), (1.0, -3), (TAP, 0), (TAP + 0.3, 6), (3.1, 0), (3.6, -5), (4.1, -5), (REACH, 0)])(t)
    p['head'] = p['head'] + V(12 * start + peer, -4 * s * np.sin(w * 0.5) + 3 * tiltk / 13, tiltk); p['neck'] = p['neck'] + V(13 * start, 0, tiltk * 0.35); p['neck.01'] = p['neck.01'] + V(9 * start, 0, 0)
    alert = Track([(0, 0), (0.4, 1), (TAP, 1), (TAP + 0.10, -1.3), (TAP + 0.45, -0.4), (2.9, 0.2), (3.5, 1), (4.1, 1), (REACH, 0)])(t)
    e2 = flick(t, 3.05, 0.6); p['ear_L'] = V(-8 * max(alert, 0) + 34 * max(-alert, 0) + 20 * e2, 5 * max(alert, 0) - 20 * max(-alert, 0), 0); p['ear_R'] = V(-8 * max(alert, 0) + 34 * max(-alert, 0), 5 * max(alert, 0) - 20 * max(-alert, 0), 0)
    lid = 0.03 + 0.9 * max(blink(t, TAP + 0.02, 0.07, 0.05, 0.16), blink(t, 3.48, 0.10, 0.03, 0.2)) - 0.03 * np.clip(alert, 0, 1); p['lid'] = V(lid, lid)
    jerk = bump(t, TAP, TAP + 0.5, 0.25); calm = 1 + 0.9 * ease(t, 0.5, 1.2) * (1 - ease(t, 3.6, 4.4))
    add = np.array(base['tail_add']) * [1, calm]
    for i in range(8): add[i, 1] += 2.2 * i * np.sin(TAU * (t - TAP) / 0.55 - 0.5 * i) * bump(t, TAP, TAP + 1.5, 0.2); add[i, 0] += 5 * jerk * (i < 4)
    p['tail_add'] = add
    return C.apply(r, p)


# -------------------------------------------------------------------------------------------------------------- sleep
SLEEP = 5.0


def sleep(r, t, f):
    p = C.sleep(); b = breathe(t, SLEEP / 2); p['breath'] = p['breath'] + 1.5 * b
    for n, k in (('spine.01', 0.6), ('spine.02', 0.9), ('spine.03', 0.7), ('chest', 0.3)): p[n] = p[n] + V(k * b, 0, 0)
    p['head_free'] = p['head_free'] + V(-0.9 * b, 0.5 * b, 0.4 * b)
    e = flick(t, 3.30); p['ear_R'] = p['ear_R'] + V(24 * e, -12 * e, 3 * e); p['ear_L'] = p['ear_L'] + V(5 * e, 0, 0)
    d = bump(t, 1.2, 1.55, 0.3) + 0.7 * bump(t, 1.52, 1.85, 0.3)                                 # a dream runs through one paw
    p['HL'][4] = 8 - 26 * d; q = p['world']['HL']; p['world']['HL'] = ((q[0][0] - 0.004 * d, q[0][1] + 0.002 * d, q[0][2]), *q[1:])
    k = bump(t, 3.45, 4.6, 0.4); add = np.zeros((8, 2)); add[6] = (0, 5 * k); add[7] = (0, 11 * k); p['tail_add'] = add
    return C.apply(r, p)


# --------------------------------------------------------------------------------------------------------------- walk
WALK_N = 24; STRIDE = 0.370; DUTY = 0.64


def foot(ph, home, reach_, lift, front):
    """ph 0 = the paw lands. Gives s, z, pitch of the foot, pitch of the toes."""
    st = DUTY
    if ph < st:
        u = ph / st; s = home + reach_ * (0.5 - u); z = 0.0
        # rolls over the ball: the heel comes up at the end
        pit = Track([(0, 6 if front else 9), (0.12, 0), (0.55, -3 if front else -6), (0.80, -14 if front else -22), (1, -36 if front else -42)])(u); toe = Track([(0, 7), (0.10, 0), (0.86, 0), (1, -12)])(u)
        z = 0.0015 * bump(u, 0.8, 1.2)
    else:
        u = (ph - st) / (1 - st)
        s = home + reach_ * (-0.5 + Track([(0, 0), (0.10, 0.02), (0.30, 0.22), (0.55, 0.62), (0.80, 0.98), (0.90, 1.035), (1, 1)])(u))
        z = lift * Track([(0, 0), (0.16, 0.42), (0.38, 1), (0.62, 0.86), (0.86, 0.26), (1, 0)])(u)
        if front: pit = Track([(0, -36), (0.20, -72), (0.40, -84), (0.62, -48), (0.84, 8), (1, 6)])(u); toe = Track([(0, -12), (0.22, -74), (0.44, -96), (0.66, -44), (0.86, 16), (1, 7)])(u)
        else: pit = Track([(0, -42), (0.18, -50), (0.42, -20), (0.70, 14), (0.88, 14), (1, 9)])(u); toe = Track([(0, -12), (0.20, -62), (0.45, -48), (0.70, -8), (0.88, 14), (1, 7)])(u)
    return s, z, pit, toe


def walk(r, t, f):
    p = C.neutral(); ph = f / WALK_N; w = TAU * ph; travel = STRIDE * DUTY
    land = dict(HL=0.0, FL=0.31, HR=0.5, FR=0.81)
    p['hips_at'] = V(0.0055 * np.cos(w - 0.32 * TAU), -0.155, 0.2090 + 0.0030 * np.cos(2 * (w - 0.30 * TAU)))
    p['hips'] = V(1.2 * np.sin(2 * w + 0.6), 5.0 * np.cos(w), 3.6 * np.cos(w - 0.30 * TAU))
    cy = 4.2 * np.cos(w - 0.31 * TAU); cr = -3.0 * np.cos(w - 0.62 * TAU); hw = np.sin(2 * (w - 0.31 * TAU))
    p['spine.01'] = V(-3 + 0.6 * hw, 2.6 * np.cos(w - 0.4), 2.2 * np.cos(w - 0.36 * TAU)); p['spine.02'] = V(-4, -0.6 * np.cos(w), 0.6 * np.cos(w - 0.3 * TAU))
    p['spine.03'] = V(-4 - 0.8 * hw, 0.5 * cy, 0.5 * cr); p['chest'] = V(-3 - 1.2 * hw, cy, cr)
    p['neck.01'] = V(-9 - 0.6 * hw, 0.5 * cy, 0.4 * cr); p['neck'] = V(-17 + 0.8 * np.sin(2 * (w - 0.36 * TAU)), 0.2 * cy, 0); p['head'] = V(-7 + 1.1 * np.sin(2 * (w - 0.42 * TAU)), 0.8 * np.cos(w - 0.2 * TAU), 0)
    for k, a in land.items():
        front = k[0] == 'F'; s = 1 if k[1] == 'L' else -1; x = 0.0165 if front else 0.0215
        home = 0.0930 if front else -0.1480
        fs, z, pit, toe = foot((ph - a) % 1, home, travel, 0.034 if front else 0.026, front); sw = max(z, 0) / 0.034
        p[k] = V(s * (x + 0.007 * sw), fs, C.S.J['fball' if front else 'hball'][2] + z, pit, toe, s * (3 if front else 5))
        if front:                                                         # shoulder blade up under load, down in the air
            q = (ph - a) % 1; p['blade'][0 if s > 0 else 1] = 0.0070 * Track([(0, -0.3), (0.30, 1), (0.56, 0.4), (0.80, -0.7), (1, -0.3)])(q)
    p['breath'] = 0.3
    for i in range(8):
        p['tail'][i] = V((20, 13, 3, -8, -14, -17, -18, -16)[i] + (0.6 + 0.40 * i) * np.sin(2 * w - 0.55 * i), (1.6 + 0.95 * i) * np.cos(w - 0.9 - 0.62 * i))
    p['tail'][0] += V(0, -3.5 * np.cos(w)); p['ear_L'] = V(-3, 2, 0); p['ear_R'] = V(-3, 2, 0); p['lid'] = V(0.03, 0.03)
    return C.apply(r, p)


ACTIONS = dict(
    sit=lambda rg: bake(rg, 'sit', int(SIT * FPS), FPS, sit, marks={'ear': 0.62 * FPS, 'look': 1.6 * FPS, 'blink': 4.62 * FPS}),
    crouch=lambda rg: bake(rg, 'crouch', int(CROUCH * FPS), FPS, crouch),
    reach=lambda rg: bake(rg, 'reach', int(REACH * FPS) + 1, FPS, reach, loop=False, marks={'lift': 0.8 * FPS, 'touch': round(TAP * FPS), 'shake': 2.4 * FPS, 'down': 3.58 * FPS}),
    sleep=lambda rg: bake(rg, 'sleep', int(SLEEP * FPS), FPS, sleep, marks={'ear': 3.3 * FPS}),
    walk=lambda rg: bake(rg, 'walk', WALK_N, FPS, walk, speed=STRIDE / (WALK_N / FPS)))

if __name__ == '__main__':
    args = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
    rg = bpy.data.objects['rig']; bpy.context.scene.render.fps = FPS
    for n in (args or ACTIONS):
        miss = ACTIONS[n](rg); worst = {}
        for m in miss:
            for k, v in (m or {}).items(): worst[k] = max(worst.get(k, 0), v)
        print('   legs too short by mm:', {k: round(v * 1000, 1) for k, v in worst.items()})
    rg.animation_data.action = bpy.data.actions[(args or ['sit'])[0]]
    bpy.context.scene.frame_set(1)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(WORK, 'cat.blend'), compress=True)
