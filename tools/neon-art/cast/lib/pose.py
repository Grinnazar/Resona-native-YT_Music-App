"""Animator's hands: poses in armature space (own forward and inverse kinematics), keys, springs, writing actions.
All positions are (x side, s forward, z up); rotations are turns about the rest pose's side / forward / up axes:
pitch > 0 looks up, yaw > 0 turns to the figure's left (+x), roll > 0 leans to the figure's left."""
import bpy, math, numpy as np
from mathutils import Matrix, Vector, Quaternion
from sdf import pchip

FLIP = np.array([1, -1, 1.0])


def R(pitch=0, yaw=0, roll=0):
    """Degrees, in (x, s, z) thinking, given as a matrix for Blender space."""
    p, w, r = (math.radians(v) for v in (pitch, yaw, roll))
    # Blender: forward is -Y, left is +X. Looking up = turning forward (-Y) towards +Z = negative turn about +X.
    return np.array((Matrix.Rotation(w, 3, 'Z') @ Matrix.Rotation(-p, 3, 'X') @ Matrix.Rotation(r, 3, 'Y')))


def axis(a, deg):
    return np.array(Matrix.Rotation(math.radians(deg), 3, Vector(a)))


def swing(a, b):
    """Smallest turn that brings direction a to b."""
    a, b = a / np.linalg.norm(a), b / np.linalg.norm(b)
    return np.array(Vector(a).rotation_difference(Vector(b)).to_matrix())


class Rig:
    def __init__(s, ob):
        s.ob = ob; s.names = [b.name for b in ob.data.bones]; s.b = {}
        for b in ob.data.bones:
            m = np.array(b.matrix_local)
            s.b[b.name] = dict(parent=b.parent.name if b.parent else None, M=m, R=m[:3, :3], h=np.array(b.head_local), t=np.array(b.tail_local), L=b.length)
        s.reset()

    def reset(s):
        s.D, s.H, s.S = {}, {}, {}           # turn against rest, head position, scale of every bone
        return s

    def dt(s, n):
        """Turn of a bone, or of its parents when it was not posed."""
        while n is not None and n not in s.D: n = s.b[n]['parent']
        return s.D[n] if n else np.eye(3)

    def at(s, n):
        """Where the head of the bone is now."""
        if n in s.H: return s.H[n]
        p = s.b[n]['parent']
        if p is None: return s.b[n]['h'].copy()
        return s.at(p) + s.dt(p) @ (s.b[n]['h'] - s.b[p]['h'])

    def tip(s, n):
        return s.at(n) + s.dt(n) @ (s.b[n]['t'] - s.b[n]['h'])

    def point(s, n, rest):
        """Where a point that is fixed to bone n in the rest pose is now (Blender space)."""
        return s.at(n) + s.dt(n) @ (np.asarray(rest) - s.b[n]['h'])

    def turn(s, n, L, move=None):
        """Turn n by L relative to its parent (axes of the rest pose carried along)."""
        p = s.b[n]['parent']; h = s.at(n); s.D[n] = s.dt(p) @ L
        s.H[n] = h if move is None else h + s.dt(p) @ np.asarray(move, float)
        return s

    def place(s, n, D, h=None):
        s.H[n] = s.at(n) if h is None else np.asarray(h, float); s.D[n] = D
        return s

    def aim(s, n, target, base=None):
        """Bone n points at the target with the smallest twist against its parent."""
        h = s.at(n); D0 = s.dt(s.b[n]['parent']) if base is None else base
        d = D0 @ (s.b[n]['t'] - s.b[n]['h'])
        s.H[n] = h; s.D[n] = swing(d, np.asarray(target) - h) @ D0
        return s

    def limb(s, a, b, target, pole, stretch=0.995):
        """Two bones a, b reach the target; the joint bends towards the pole direction."""
        h = s.at(a); la, lb = s.b[a]['L'], s.b[b]['L']; v = np.asarray(target, float) - h; d = np.linalg.norm(v)
        dd = np.clip(d, abs(la - lb) * 1.02 + 1e-5, (la + lb) * stretch); v = v / d
        ca = (la * la + dd * dd - lb * lb) / (2 * la * dd); sa = math.sqrt(max(1 - ca * ca, 0))
        p = np.asarray(pole, float); p = p - v * (p @ v); p /= np.linalg.norm(p) + 1e-9
        knee = h + v * la * ca + p * la * sa
        # hinge keeps its side: turn the rest hinge plane into the new one
        def frame3(x, n):
            x = x / np.linalg.norm(x); n = n - x * (n @ x); n = n / (np.linalg.norm(n) + 1e-9)
            return np.stack([x, n, np.cross(x, n)], 1)
        ra, rb = s.b[a]['t'] - s.b[a]['h'], s.b[b]['t'] - s.b[b]['h']
        hin0 = np.cross(ra, rb); end = h + v * dd; hin = np.cross(knee - h, end - knee)
        if np.linalg.norm(hin) < 1e-7: hin = np.cross(v, p) * -1
        s.H[a] = h; s.D[a] = frame3(knee - h, hin) @ frame3(ra, hin0).T
        s.H[b] = knee; s.D[b] = frame3(end - knee, hin) @ frame3(rb, hin0).T
        return end, float(d - dd)

    def basis(s, n):
        """Pose channels (location, quaternion, scale) of a bone."""
        b = s.b[n]; p = b['parent']; h = s.at(n); D = s.dt(n)
        Mp = np.eye(4); Mp[:3, :3] = D @ b['R']; Mp[:3, 3] = h
        if p is None: P0 = np.eye(4); PM = np.eye(4)
        else:
            P0 = s.b[p]['M']; PM = np.eye(4); PM[:3, :3] = s.dt(p) @ s.b[p]['R']; PM[:3, 3] = s.at(p)
        off = np.linalg.inv(P0) @ b['M']
        m = Matrix(np.linalg.inv(PM @ off) @ Mp)
        l, q, _ = m.decompose()
        return l, q, s.S.get(n, (1, 1, 1))


def bake(rg, name, frames, fps, posefn, loop=True, speed=None, marks=None, every=1):
    """posefn(rig, time in seconds, frame index) poses the rig for every frame; keys everything."""
    from bpy_extras import anim_utils
    r = Rig(rg); ob = rg
    act = bpy.data.actions.get(name)
    if act: bpy.data.actions.remove(act)
    act = bpy.data.actions.new(name); act.use_fake_user = True
    ob.animation_data_create(); ob.animation_data.action = act
    slot = act.slots.new(id_type='OBJECT', name='rig'); ob.animation_data.action_slot = slot
    bag = anim_utils.action_ensure_channelbag_for_slot(act, slot)
    idx = list(range(0, frames, every))
    if idx[-1] != frames - 1: idx.append(frames - 1)
    data = {n: np.empty((len(idx), 10)) for n in r.names}; info = []
    for k, f in enumerate(idx):
        r.reset(); info.append(posefn(r, f / fps, f))
        for n in r.names:
            l, q, sc = r.basis(n)
            d = data[n]; q = np.array(q)
            if k and q @ d[k - 1, 3:7] < 0: q = -q
            d[k, :3], d[k, 3:7], d[k, 7:] = l, q, sc
    for n in r.names:
        pb = ob.pose.bones[n]; pb.rotation_mode = 'QUATERNION'; d = data[n]
        for path, sl, rest in (('location', slice(0, 3), 0), ('rotation_quaternion', slice(3, 7), None), ('scale', slice(7, 10), 1)):
            for i, col in enumerate(range(sl.start, sl.stop)):
                v = d[:, col]
                if path != 'rotation_quaternion' and np.abs(v - rest).max() < 1e-6: continue
                fc = bag.fcurves.new(f'pose.bones["{n}"].{path}', index=i, group_name=n)
                fc.keyframe_points.add(len(idx))
                co = np.empty(len(idx) * 2); co[0::2] = np.array(idx) + 1; co[1::2] = v
                fc.keyframe_points.foreach_set('co', co)
                fc.keyframe_points.foreach_set('interpolation', np.full(len(idx), 1, np.int32) if every == 1 else np.full(len(idx), 2, np.int32)); fc.update()
    act.use_frame_range = True; act.frame_start, act.frame_end = 1, frames; act.use_cyclic = loop
    if speed is not None: act['speed'] = float(speed)
    for m, f in (marks or {}).items():
        act.pose_markers.new(m).frame = int(round(f)) + 1
    print(f'ACTION {name}: {frames} frames ({frames / fps:.2f} s){" loop" if loop else ""}{f" speed {speed:.3f}" if speed else ""} {marks or ""}')
    return info


class Track:
    """Curve through (time, value) keys. Equal neighbours hold still; loops close on themselves."""
    def __init__(s, keys, loop=None):
        k = sorted(keys); s.t = np.array([a for a, _ in k], float); s.v = np.array([np.atleast_1d(b) for _, b in k], float); s.loop = loop
        if loop:
            n = min(3, len(k))
            s.t = np.concatenate([s.t[-n:] - loop, s.t, s.t[:n] + loop]); s.v = np.concatenate([s.v[-n:], s.v, s.v[:n]])

    def __call__(s, t):
        if s.loop: t = t % s.loop
        if len(s.t) == 1: r = s.v[0]
        else: r = np.array([float(pchip(s.t, s.v[:, i], np.array([t]))[0]) for i in range(s.v.shape[1])])
        return r if len(r) > 1 else float(r[0])


def ease(t, a, b):
    x = min(max((t - a) / (b - a), 0), 1)
    return x * x * x * (x * (6 * x - 15) + 10)


def bump(t, a, b, sharp=0.5):
    """0 -> 1 -> 0 between a and b, the top at `sharp` of the way."""
    if t <= a or t >= b: return 0.0
    m = a + (b - a) * sharp
    return ease(t, a, m) if t < m else 1 - ease(t, m, b)


def springs(target, dt, freq, damp, loop, rounds=3):
    """Follow-through: every column of target (frames, n) is chased by a damped spring; columns may have own freq/damp."""
    T = np.asarray(target, float); n = T.shape[1]; w = 2 * np.pi * np.broadcast_to(freq, n); z = np.broadcast_to(damp, n)
    x, v = T[0].copy(), np.zeros(n); out = np.empty_like(T); sub = 4; h = dt / sub
    for r in range(rounds if loop else 1):
        for f in range(len(T)):
            for _ in range(sub):
                a = w * w * (T[f] - x) - 2 * z * w * v; v = v + a * h; x = x + v * h
            out[f] = x
    return out
