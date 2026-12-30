"""The last train of the night: one carriage with a long seat, three wide windows, a door and the way to the next car."""
import sys
import os; sys.path.insert(0, os.environ['NEON_TOOLS'])
import importlib, kit; importlib.reload(kit)
from kit import *
# Lamps: 0 the ceiling, 1 display and lamps at the door, 2 3 4 what falls in from outside at the left, middle and right window,
# 5 the umbrella, 6 the next car, 7 the dim light of the town
s = Set('train', 23); R = s.rng
white, panel, dark, steel, black = mat('plain', '#b9b4be', .5), mat('plain', '#8f8a9c', .55), mat('plain', '#23212e', .6), mat('metal', '#b8bcc8', .35), mat('plain', '#0b0b10', .5)
rubber, floor = mat('plain', '#15151b', .7), mat('concrete', '#4a4754', .45, flags=F_WET)
plush, plush2, piping = mat('leather', '#1f6a72', 1.5), mat('leather', '#257a80', 1.5), mat('plain', '#e0a848', .7)
L, E, Y = -3.6, 7.2, 1.42      # left end, right end, the wall with the windows


def cushion(c, size, r, m, obj, skip=''):
    """A soft box: flat in the middle of each side, round at all edges."""
    h = np.array(size) / 2; t = [0, .32, .68, 1]
    line = lambda a: np.array([-h[a] + r * q for q in t] + [h[a] - r * q for q in t[::-1]])
    flat, soft = ([], []), ([], [])
    for a in range(3):
        o = [k for k in range(3) if k != a]; u, w = line(o[0]), line(o[1])
        for sgn in (-1, 1):
            if ['lr', 'fk', 'bt'][a][sgn > 0] in skip: continue
            for i in range(len(u) - 1):
                for j in range(len(w) - 1):
                    q = []
                    for x, y in ((u[i], w[j]), (u[i + 1], w[j]), (u[i + 1], w[j + 1]), (u[i], w[j + 1])):
                        p = np.zeros(3); p[a], p[o[0]], p[o[1]] = sgn * h[a], x, y
                        k = np.clip(p, -(h - r), h - r); d = p - k; q.append(k + d / max(np.linalg.norm(d), 1e-9) * r)
                    if (sgn > 0) == (a == 1): q = q[::-1]
                    v, f = flat if i == j == 3 or (i == 3 and j == 3) else soft; f.append(tuple(range(len(v), len(v) + 4))); v += q
    for (v, f), smooth in ((flat, False), (soft, True)): s.add(obj, np.array(v) + c, f, m, smooth=smooth)

# ------------------------------------------------------------------ floor and ceiling
for i in range(9): s.quad((L + .6 + i * 1.2, 0, 0), 1.2, 2.84, floor, '+z', obj='floor')
s.box(((L + E) / 2, .82, .004), (E - L, .035, .008), mat('plain', '#d8b030', .6), 0, 'floor_line')
prof = [(-1.42, 1.98), (-1.26, 2.14), (-.86, 2.24), (.86, 2.24), (1.26, 2.14), (1.42, 1.98)]
for (y0, z0), (y1, z1) in zip(prof[:-1], prof[1:]):
    for i in range(9):
        a, b = L + i * 1.2, L + (i + 1) * 1.2; s.add('ceiling', [(a, y0, z0), (a, y1, z1), (b, y1, z1), (b, y0, z0)], [(0, 1, 2, 3)], white)
# two rows of lamps behind milk glass, seams between them, and the round fans
n = 0
for y in (-.52, .52):
    for i in range(8):
        x = L + .75 + i * 1.34; s.box((x, y, 2.225), (1.26, .20, .05), steel, .01, 'lamp_frame'); s.quad((x, y, 2.196), 1.16, .13, mat('plain', '#fff0e4', .4, 0, 6.5, 1 + n % 8), '-z', obj='lamps'); n += 3
for x in (-2.0, 1.0, 4.0):
    s.lathe([(0, .30), (.02, .33), (.05, .30)], (x, 0, 2.19), (0, 0, 1), panel, 26, 'fans'); [s.lathe([(0, r), (.008, r + .008), (.016, r)], (x, 0, 2.182), (0, 0, 1), steel, 26, 'fans', caps=False) for r in (.08, .15, .22, .28)]
for i in range(8): s.box((L + 1.4 + i * 1.34, 0, 2.236), (.015, 1.72, .012), panel, 0, 'seams')
# ------------------------------------------------------------------ the wall with the windows
WIN = (-2.35, -.15, 2.05); W, Z0, Z1 = 1.86, .94, 1.80
DOOR = 4.40
def wall(x0, x1, z0, z1, m=white):
    n = max(1, round((x1 - x0) / 1.1))
    for i in range(n): a = x0 + (x1 - x0) * i / n; b = x0 + (x1 - x0) * (i + 1) / n; s.box(((a + b) / 2, Y + .05, (z0 + z1) / 2), (b - a, .10, z1 - z0), m, 0, 'wall', skip='lr')
wall(L, 3.45, .0, Z0, panel); wall(L, 3.45, Z1, 2.0); wall(5.35, E, 0, 2.0)
e = [L] + [q for x in WIN for q in (x - W / 2, x + W / 2)] + [3.45]
for a, b in zip(e[::2], e[1::2]): wall(a, b, Z0, Z1)
for k, x in enumerate(WIN):
    # frame with round corners, a bar, glass that knows it is raining
    p = []
    for cx, cz, a0 in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
        for a in range(0, 91, 18): t = math.radians(a0 + a); p.append((x + cx * (W / 2 - .09) + math.cos(t) * .09, Y - .012, (Z0 + Z1) / 2 + cz * ((Z1 - Z0) / 2 - .09) + math.sin(t) * .09))
    s.tube(p, .022, steel, 8, 'frames', closed=True)
    for cx, cz in ((1, 1), (-1, 1), (-1, -1), (1, -1)): s.box((x + cx * (W / 2 - .012), Y + .05, (Z0 + Z1) / 2 + cz * ((Z1 - Z0) / 2 - .012)), (.03, .10, .03), white, 0, 'corners')
    s.box((x, Y + .02, 1.55), (W, .03, .028), steel, .006, 'bars'); s.box((x, Y - .03, Z0 - .02), (W + .06, .07, .03), steel, .008, 'sills')
    s.quad((x, Y + .055, (Z0 + Z1) / 2), W, Z1 - Z0, mat('plain', '#0a0e18', .1, aux=15, flags=F_GLASS), obj='glass'); s.mark('window', x, Y + .055, (Z0 + Z1) / 2)
    s.box((x + .25, Y - .035, 1.565), (.12, .02, .02), steel, .005, 'handles')
# posters above the windows, under a bent rail
ads = ['poster_live', 'ad_moon', 'poster_cat', 'ad_eye', 'poster_bath', 'poster_fm', 'poster_wave', 'poster_ramen']
STR = {'sign_records': 1.05, 'sign_hotel': 1.05, 'sign_cafe': 1.05, 'sign_game': 1.05}
x = L + .62
for i, q in enumerate(['sign_cafe', 'sign_game', 'sign_records', 'sign_hotel', 'sign_game', 'sign_cafe', 'sign_records']):
    s.quad((x, 1.315, 1.945), .98, .235, mat('plain', '#d8d4dc', .5, flags=F_PRINT), pic=q, obj='posters', tilt=math.radians(-38)); x += 1.02
s.box(((L + 3.45) / 2, 1.375, 1.86), (3.45 - L, .02, .02), steel, 0, 'poster_rail'); s.box(((L + 3.45) / 2, 1.235, 2.035), (3.45 - L, .02, .02), steel, 0, 'poster_rail')
# the rack
for y, z in ((1.05, 1.80), (1.13, 1.795), (1.21, 1.79), (1.29, 1.785)): s.cyl((L, y, z), (3.42, y, z), .011, steel, 8, 'rack')
for x in np.linspace(L + .3, 3.30, 5): s.tube([(x, 1.40, 1.72), (x, 1.22, 1.765), (x, 1.03, 1.775), (x, 1.02, 1.82)], .013, steel, 7, 'rack')
# ------------------------------------------------------------------ the long seat
n = 14; w = (3.36 - L) / n
for i in range(n):
    x = L + (i + .5) * w; m = plush if i % 2 else plush2
    cushion((x, 1.09, .405), (w - .006, .53, .13), .045, m, 'seat', 'b'); cushion((x, 1.315, .70), (w - .006, .12, .46), .045, m, 'back', 'bk')
s.box(((L + 3.36) / 2, 1.09, .345), (3.36 - L, .50, .03), steel, .008, 'seat_base')
s.box(((L + 3.36) / 2, 1.20, .17), (3.36 - L, .30, .32), dark, 0, 'heater', skip='kb')
for i in range(46): s.box((L + .12 + i * .15, 1.045, .18), (.09, .012, .20), black, 0, 'heater', skip='kb')
# the board at the end of the seat, with a pole
s.box((3.42, 1.12, .82), (.035, .58, .98), white, .015, 'board'); s.pipe([(3.42, .80, 0), (3.42, .80, 1.42), (3.42, .92, 1.62), (3.42, .92, 2.2)], .017, steel, seg=10)
for x in (1.30,): s.pipe([(x, .80, .36), (x, .74, .70), (x, .74, 1.60), (x, .84, 1.82), (x, .84, 2.2)], .016, steel, seg=10)
# ------------------------------------------------------------------ the door
for sx in (-1, 1):
    x = DOOR + sx * .44
    s.box((x, Y + .02, .47), (.86, .05, .94), white, .01, 'door'); s.box((x, Y + .02, 1.90), (.86, .05, .16), white, .01, 'door')
    for q in (-1, 1): s.box((x + q * .37, Y + .02, 1.38), (.12, .05, .90), white, 0, 'door')
    s.quad((x, Y + .03, 1.38), .62, .90, mat('plain', '#0a0e18', .1, aux=15, flags=F_GLASS), obj='glass')
    s.box((x - sx * .30, Y - .015, 1.02), (.03, .03, .16), dark, .006, 'door'); s.quad((x + sx * .02, Y - .007, .78), .17, .25, mat('plain', '#e0d8c8', .6, flags=F_PRINT), pic='stickers', obj='door')
s.box((DOOR, Y, 1.0), (.02, .06, 2.0), rubber, 0, 'door')
for sx in (-1, 1): s.box((DOOR + sx * .93, Y - .01, 1.0), (.08, .10, 2.0), steel, .01, 'door_frame')
s.box((DOOR, 1.33, 2.06), (1.7, .16, .24), dark, .015, 'display'); s.mark('display', DOOR, 1.245, 2.06)
s.quad((DOOR, 1.33, 1.935), 1.4, .03, mat('plain', '#8ff0ff', .4, 1, 5.0, 9), '-z', obj='door_lamp')
s.box((DOOR, 1.20, .006), (1.76, .40, .012), mat('metal', '#8a8c98', .4), 0, 'step')
# short seat behind it, and the end of the carriage
for i in range(3): cushion((5.72 + i * .47, 1.09, .405), (.464, .53, .13), .045, plush, 'seat', 'b'); cushion((5.72 + i * .47, 1.315, .70), (.464, .12, .46), .045, plush, 'back', 'bk')
s.box((5.46, 1.12, .82), (.035, .58, .98), white, .015, 'board'); s.pipe([(5.46, .80, 0), (5.46, .80, 2.2)], .017, steel, seg=10)
def end(x, d):
    # d: 1 on the right, -1 on the left
    for y in (.91, -.91): s.box((x, y, 1.12), (.06, 1.02, 2.24), white, 0, 'end')
    s.box((x, 0, 2.08), (.06, .82, .34), white, 0, 'end'); s.box((x + .02 * d, 0, .42), (.05, .80, .84), panel, .01, 'end')
    for y in (-1, 1): s.box((x + .02 * d, y * .36, 1.38), (.05, .10, 1.08), panel, .01, 'end'); s.box((x - .03 * d, y * .43, .97), (.03, .05, 1.94), steel, .008, 'end')
    s.quad((x + .03 * d, 0, 1.38), .64, 1.08, mat('plain', '#0a0e18', .1, flags=F_GLASS), '-x' if d > 0 else '+x', obj='glass_end')
    s.box((x - .035 * d, .28, 1.02), (.03, .03, .20), dark, .006, 'end'); s.quad((x - .036 * d, -.70, 1.42), .30, .45, mat('plain', '#d8d4dc', .5, flags=F_PRINT), '-x' if d > 0 else '+x', pic='poster_wave', obj='end')
    s.box((x - .06 * d, .78, .24), (.10, .16, .46), mat('plain', '#b8322c', .4), .02, 'fire'); s.box((x - .04 * d, .78, .62), (.03, .22, .10), mat('plain', '#e8e0d8', .5), .005, 'fire')
end(E, 1); end(L, -1)
s.quad((L - 1.4, 0, 1.2), 2.4, 2.4, mat('plain', '#0c0c14', .8), '+x', obj='next')
# through that window: the next car, always in motion
s.quad((E + 3.6, 0, 1.2), 2.6, 2.2, mat('plain', '#ffb27a', .5, 6, 1.6), '-x', obj='next')
for y in (-.75, -.45, .45, .75):
    for k in range(4): s.tube([(E + .9 + k * .7, y + .06 * math.cos(q), 1.50 + .06 * math.sin(q)) for q in np.linspace(0, math.tau, 12, endpoint=False)], .012, black, 5, 'next', closed=True); s.cyl((E + .9 + k * .7, y, 1.56), (E + .9 + k * .7, y, 2.0), .012, black, 5, 'next')
s.box((E + 2.6, .95, .5), (1.6, .5, 1.0), black, .05, 'next'); s.box((E + 1.9, .85, 1.0), (.34, .4, .5), black, .08, 'next'); s.ball((E + 1.9, .85, 1.38), .115, black, 12, 'next')
# poles and rails for the straps
for y in (-.62, .62):
    s.cyl((L, y, 1.93), (E - .05, y, 1.93), .015, steel, 9, 'rails')
    for x in (-2.9, -.9, 1.1, 3.1, 5.6): s.cyl((x, y, 1.93), (x, y, 2.24), .012, steel, 8, 'rails')
for i in range(19):
    x = L + .45 + i * .52
    if x < 3.3 or x > 5.6: s.mark('strap', x, .62, 1.93)
for x in (-1.7, .55, 2.75, 5.2): s.mark('banner', x, 0, 2.20); s.box((x, 0, 2.205), (.03, .74, .03), steel, 0, 'banner_rail')
# ------------------------------------------------------------------ what people left behind
SEAT = .462
s.mark('cat', -.42, 1.05, SEAT); s.mark('record', .30, 1.135, SEAT + .016)
# an umbrella that still drips, a lamp in its shaft, and the water under it
u, cloth = (3.26, .70, .02), mat('plain', '#ff4fb0', .6, 5, .75)
a, b = np.array(u), np.array((3.375, .86, .80)); d = (b - a) / np.linalg.norm(b - a)
s.lathe([(0, .006), (.05, .012), (.12, .040), (.30, .052), (.50, .040), (.60, .020), (.62, .012)], a, d, cloth, 14, 'umbrella'); s.cyl(a - d * .03, a, .006, steel, 6, 'umbrella')
s.tube([a + d * .62, a + d * .74, a + d * .78 + (0, .0, .0)], .009, mat('plain', '#ffd0ea', .3, 5, 6, 0, F_TUBE), 7, 'umbrella_shaft')
s.tube([a + d * .78 + np.array((.035 * math.sin(t), -.035 * math.sin(t) * .2, .035 * (1 - math.cos(t)))) for t in np.linspace(0, math.pi * 1.15, 9)], .010, mat('wood', '#5a3420', .5), 8, 'umbrella_grip')
# a drink can will roll here; a ticket, a paper cup under the seat
s.quad((-1.15, .62, .003), .11, .06, mat('plain', '#e8d8b0', .7), '+z', obj='ticket', turn=.0); s.lathe([(0, .026), (.085, .036), (.087, .038), (.09, .036)], (1.9, 1.02, 0), (0, 0, 1), mat('plain', '#e8e0d8', .7), 14, 'cup')
# ------------------------------------------------------------------ the other side, seen only from the corner of the eye
for i in range(9):
    x = L + .6 + i * 1.2; s.quad((x, -Y, Z0 / 2), 1.2, Z0, panel, '+y', obj='wall2'); s.quad((x, -Y, (Z1 + 2.0) / 2), 1.2, 2.0 - Z1, white, '+y', obj='wall2')
OTHER = (-2.35, -.15, 2.05, 5.9); e = [L] + [q for x in OTHER for q in (x - W / 2, x + W / 2)] + [E]
for a, b in zip(e[::2], e[1::2]):
    if b - a > .02: s.quad(((a + b) / 2, -Y, (Z0 + Z1) / 2), b - a, Z1 - Z0, white, '+y', obj='wall2')
for x in OTHER:
    s.quad((x, -Y - .04, (Z0 + Z1) / 2), W, Z1 - Z0, mat('plain', '#07090f', .12), '+y', obj='wall2')
    s.tube([(x + cx * (W / 2 - .09) + math.cos(math.radians(a0 + a)) * .09, -Y + .012, (Z0 + Z1) / 2 + cz * ((Z1 - Z0) / 2 - .09) + math.sin(math.radians(a0 + a)) * .09) for cx, cz, a0 in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)) for a in range(0, 91, 18)], .022, steel, 8, 'frames', closed=True)
for i in range(10): cushion((L + (i + .5) * w, -1.09, .405), (w - .006, .53, .13), .045, plush if i % 2 else plush2, 'seat2', 'b'); cushion((L + (i + .5) * w, -1.315, .70), (w - .006, .12, .46), .045, plush if i % 2 else plush2, 'back2', 'bf')
s.box((L + 5 * w, -1.20, .17), (10 * w, .30, .32), dark, 0, 'heater', skip='fb')
# Lamps outside: long, so that their light comes through the windows in patches
for g, x in ((2, -3.1), (3, -.1), (4, 3.4)):
    s.quad((x, 4.6, 3.1), 1.5, .8, mat('plain', '#ffffff', 1, g, 22), obj='x_out'); s.quad((x, 2.6, .9), 1.7, .9, mat('plain', '#ffffff', 1, g, 1.6), obj='x_out')
for e in ((2.9, -1.0, 1.5), (-1.0, -.9, 1.2), (.2, -.2, .9), (-3.0, -.8, 1.3), (1.2, -.7, 1.7)): s.mark('eye', *e)
s.marks['sky'] = [[.35]]
s.marks['probe_box'] = [[-3.2, -1.0, .1, 6.4, 1.15, 1.9, 13, 4, 4]]
s.finish()
