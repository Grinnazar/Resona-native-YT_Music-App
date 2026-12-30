"""The big crossing of the quarter, mostly seen from above: wet asphalt, stripes that are lamps, four corners with shops."""
import sys
import os; sys.path.insert(0, os.environ['NEON_TOOLS'])
import importlib, kit; importlib.reload(kit)
from kit import *
DELA = os.environ['NEON_TOOLS'] + '/../../assets/fonts/DelaGothicOne.ttf'
# Lamps: 0 pink screens, 1 cyan signs, 2 stripes, 3 stripes on the diagonals, 4 street lamps, 5 violet and orange signs, 6 shops, 7 sky
s = Set('crossing', 31); R = s.rng
road, patch, pave, curb = mat('asphalt', '#40404c', .55, flags=F_WET), mat('asphalt', '#3c3c48', .5, flags=F_WET), mat('pavers', '#6c6a78', .7, flags=F_WET), mat('concrete', '#8a8896', .8)
dark, steel, galv, paint = mat('plain', '#101018', .7), mat('metal', '#3a3d4a', .8), mat('metal', '#7c8494', .7), mat('asphalt', '#c4c4c0', .6, flags=F_WET)
W, K = 7.0, 23.0     # half the road, half of everything
def flat(x, y, w, h, m, z=0.0, turn=0.0, obj='paint', pic=None):
    with s.at(x, y, z, turn=turn): s.quad((0, 0, 0), w, h, m, '+z', obj=obj, pic=pic)
# Road, in pieces for the light map
for i in range(7):
    for j in range(7): flat(-6 + 2 * i, -6 + 2 * j, 2, 2, road, obj='road')
for i in range(8):
    for q in range(4):
        a = W + 2 * i + 1
        for (x, y) in ((a, -5.25 + 3.5 * q), (-a, -5.25 + 3.5 * q)): flat(x, y, 2, 3.5, road, obj='road')
        for (x, y) in ((-5.25 + 3.5 * q, a), (-5.25 + 3.5 * q, -a)): flat(x, y, 3.5, 2, road, obj='road')
for q in range(4): flat(-5.25 + 3.5 * q, 34, 3.5, 22, road, obj='road')
for x, y, w, h in ((-3.1, 1.2, 1.6, 2.6), (2.2, -4.1, 2.4, 1.1), (4.6, 3.6, 1.2, 1.9), (-5.2, -4.8, 1.3, 1.5), (1.6, 14.5, 1.4, 5.0), (-13.5, 2.0, 4.2, 1.2)): flat(x, y, w, h, patch, .003)
# Stripes: the crossing is an equaliser that everybody walks on
for i in range(13):
    d = -6.0 + i
    m = lambda: mat('plain', '#d8f0ff', .55, 2, 1.5, 1 + abs(i - 6) * 2, F_WET)
    for side in (-1, 1): flat(side * 9.7, d, 4.0, .52, m(), .008); flat(d, side * 9.7, .52, 4.0, m(), .008)
for i in range(-7, 8):
    if abs(i) < 2: continue
    d = i * .92 * .7071
    for sx in (-1, 1): flat(sx * d, d, .50, 2.7, mat('plain', '#ff9ad8', .55, 3, 1.5, 1 + abs(i) * 2 - 1, F_WET), .008, turn=sx * math.pi / 4)
# Lines and words for the cars
for side in (-1, 1):
    flat(side * 12.3, side * -3.5, .36, 6.6, paint, .006); flat(side * 3.5, side * 12.3, 6.6, .36, paint, .006)
    for q in range(5): flat(side * (14 + q * 2.0), 0, 1.2, .14, paint, .006); flat(0, side * (14 + q * 2.0), .14, 1.2, paint, .006)
    flat(side * 15.5, side * -5.2, .14, .1, paint, .006); flat(side * 15.6, side * -3.4, 1.7, 1.7, mat('plain', '#c8c8c4', 1, flags=F_PRINT | F_PAINT | F_WET), .010, turn=side * math.pi / 2, pic='stop'); flat(side * 3.4, side * 15.6, 1.7, 1.7, mat('plain', '#c8c8c4', 1, flags=F_PRINT | F_PAINT | F_WET), .010, turn=math.pi if side > 0 else 0, pic='stop')
def disc(x, y, r, m, z, n=20, obj='lids'): s.add(obj, [(x + math.cos(i / n * math.tau) * r, y + math.sin(i / n * math.tau) * r, z) for i in range(n)], [tuple(range(n))], m)
for x, y in ((-1.2, 3.9), (3.4, -1.7), (-4.6, 8.6), (5.2, 12.9), (-12.8, -2.6), (1.4, -13.5)):
    disc(x, y, .36, mat('metal', '#4a4c58', .9), .007); disc(x, y, .29, mat('rust', '#5a5058', .8), .009)
    for q in range(5): flat(x, y - .18 + q * .09, .40, .030, dark, .011, turn=.4, obj='lids')
# Four corners
for sx in (-1, 1):
    for sy in (-1, 1):
        for i in range(4):
            for j in range(4):
                x, y, w = W + 2 + 4 * i, W + 2 + 4 * j, 4.0
                if i == 0 and j == 0: s.add('walk', [(sx * a, sy * b, .13) for a, b in ((9.2, 7), (11, 7), (11, 11), (7, 11), (7, 9.2))][::1 if sx * sy > 0 else -1], [(0, 1, 2, 3, 4)], pave)
                elif i < 2 or j < 2 or True: flat(sx * x, sy * y, w, w, pave, .13, obj='walk')
        flat(sx * 8.1, sy * 8.1, 2.2, 2.2, road, -.002, obj='road')
        for a, b, c, d in ((9.2, 7, K, 7), (7, 9.2, 7, K)): s.box((sx * (a + c) / 2, sy * (b + d) / 2, .065), (abs(c - a) + .16, abs(d - b) + .16, .14), curb, .02, 'curbs')
        with s.at(sx * 8.1, sy * 8.1, .065, turn=-sx * sy * math.pi / 4): s.box((0, 0, 0), (3.2, .16, .14), curb, .02, 'curbs')
        # yellow stones for those who cannot see
        ye = mat('pavers', '#b88a2c', .9, flags=F_WET); flat(sx * 9.7, sy * 7.45, 3.6, .55, ye, .134, obj='yellow'); flat(sx * 7.45, sy * 9.7, .55, 3.6, ye, .134, obj='yellow')
        # lamp and traffic light on one mast
        x, y = sx * 8.75, sy * 8.75
        s.cyl((x, y, .13), (x, y, 7.4), .075, steel, 10, 'masts', r2=.05); s.box((x, y, .3), (.30, .30, .4), steel, .03, 'masts')
        q = np.array([-sx, -sy, 0]) / math.sqrt(2)
        s.tube([(x, y, 7.3), *[tuple(np.array([x, y, 7.3 + .5 * t]) + q * 2.0 * t) for t in (.5, 1)]], .035, steel, 7, 'masts'); e = np.array([x, y, 7.76]) + q * 2.1; s.box(tuple(e), (.36, .36, .08), steel, .02, 'masts', turn=math.pi / 4); s.box(tuple(e - [0, 0, .05]), (.26, .26, .03), mat('plain', '#ffd8a0', .4, 4, 14), 0, 'bulbs', turn=math.pi / 4); s.mark('lamp', *(e - [0, 0, .08]))
        for t, (ax, ay) in enumerate(((-sx, 0), (0, -sy))):
            p = (x + ax * 1.9, y + ay * 1.9, 5.3); s.tube([(x, y, 5.3), p], .035, steel, 6, 'masts'); s.box(p, (1.0 if ax else .26, .26 if ax else 1.0, .34), dark, .04, 'masts')
            for k, c in enumerate(('#28e0a0', '#ffb020', '#ff3a30')):
                o = (k - 1) * .30; c3 = (p[0] + (o if ax else 0), p[1] + (0 if ax else o), p[2]); f = (0, -.14 * -sy, 0) if ax else (-.14 * -sx, 0, 0); s.ball(tuple(np.array(c3) + f), .09, mat('plain', c, .3, 5, 7 if k == (0 if t == 0 else 2) else .25, 0), 10, 'signal')
        for q in range(5):
            for (px, py) in ((11.8 + q * 1.7, 7.35), (7.35, 11.8 + q * 1.7)): s.cyl((sx * px, sy * py, .13), (sx * px, sy * py, .95), .045, galv, 8, 'posts', bevel=.015)
        for a, b in ((11.8, 7.35), (7.35, 11.8)): s.wire((sx * a, sy * b, .86), (sx * (a + (6.8 if a > b else 0)), sy * (b + (0 if a > b else 6.8)), .86), .10, galv, .014, 14, 'posts')
# Houses on the corners. The two at the back are close, the others only close the picture.
def house(x, y, w, d, h, c, seed, windows=True):
    m = mat('concrete', c, .8, aux=seed, flags=F_HOUSE if windows else 0)
    for (px, py, ww, f) in ((x, y - d / 2, w, '-y'), (x, y + d / 2, w, '+y'), (x - w / 2, y, d, '-x'), (x + w / 2, y, d, '+x')): s.quad((px, py, 4.2 + h / 2), ww, h, m, f, obj='houses')
    s.quad((x, y, h + 4.2), w, d, mat('concrete', '#3c3a48', 1), '+z', obj='roofs'); s.box((x, y - d / 2, h + 4.3), (w + .2, .3, .5), dark, 0, 'roofs'); s.box((x - w / 2, y, h + 4.3), (.3, d, .5), dark, 0, 'roofs'); s.box((x + w / 2, y, h + 4.3), (.3, d, .5), dark, 0, 'roofs')
    for q in range(4): s.box((x + R.uniform(-.35, .35) * w, y + R.uniform(-.3, .35) * d, h + 4.7), (R.uniform(.8, 1.8), R.uniform(.8, 1.6), R.uniform(.7, 1.3)), galv, .04, 'units')
    s.lathe([(0, .9), (1.6, .9), (1.8, .2)], (x + .28 * w, y + .2 * d, h + 5.0), (0, 0, 1), mat('wood', '#5c4a44'), 14, 'tanks')
def shops(x0, x1, y, face, seed):
    """A row of lit shops along a wall that looks to `face`."""
    a = {'-y': 0, '+x': math.pi / 2, '+y': math.pi, '-x': -math.pi / 2}[face]
    with s.at((x0 + x1) / 2 if face in '-y+y' else y, y if face in '-y+y' else (x0 + x1) / 2, .13, turn=a):
        L = abs(x1 - x0); n = max(1, round(L / 3.4)); w = L / n
        s.quad((0, 0, 3.55), L, 1.3, mat('tiles', '#2a2438', .8), obj='shops'); s.box((0, -.35, 3.02), (L, .8, .08), steel, .02, 'shops')
        for i in range(n):
            cx = -L / 2 + w * (i + .5); k = (seed + i * 5) % 4; cc = ('#ffb070', '#8fe0ff', '#ff8ac8', '#ffd890')[k]
            s.box((cx - w / 2, -.08, 1.5), (.24, .3, 3.0), mat('concrete', '#4a4656'), .03, 'shops'); s.quad((cx, .75, 1.5), w - .2, 3.0, mat('plaster', '#907888', 1), obj='shops')
            if (seed + i) % 5 == 3: s.quad((cx, -.02, 1.45), w - .3, 2.9, mat('shutter', '#5a5468', 1), obj='shops')
            else:
                s.quad((cx, .02, 1.55), w - .5, 2.5, mat('plain', cc, .5, 6, 1.5, 8 + (seed + i) % 6), obj='panes')
                for q in np.linspace(-.5, .5, 4)[1:-1]: s.box((cx + q * (w - .5), -.01, 1.55), (.05, .05, 2.5), dark, 0, 'shops')
                s.box((cx, -.02, .30), (w - .4, .10, .5), dark, .01, 'shops')
                for q in range(6): s.box((cx - .4 * w + q * .16 * w + R.uniform(-.05, .05), -.012, .60), (R.uniform(.12, .30), .02, R.uniform(.12, .75)), mat('plain', R.choice(['#1a1016', '#20141c', '#140e18']), 1), 0, 'goods')
            p = ('sign_records', 'sign_hotel', 'sign_cafe', 'sign_game')[(seed + i * 3) % 4]; s.box((cx, -.42, 3.45), (w - .4, .16, .72), dark, .02, 'boards'); s.quad((cx, -.505, 3.45), w - .5, .62, mat('plain', '#ffffff', 1, 5 if i % 2 else 1, 2.2, (seed + i) % 5, F_PRINT), pic=p, obj='boards')
for sx, sy, w, d, h, c, seed in ((-1, 1, 11, 11, 15, '#34304a', 71), (1, 1, 11, 11, 21, '#2c3450', 85), (-1, -1, 11, 11, 11, '#3a3048', 97), (1, -1, 11, 11, 13, '#30304a', 108)):
    cx, cy = sx * (12.2 + w / 2), sy * (12.2 + d / 2); house(cx, cy, w, d, h, c, seed)
    shops(sx * 12.2, sx * (12.2 + w), sy * 12.2, '-y' if sy > 0 else '+y', seed % 7); shops(sy * 12.2, sy * (12.2 + d), sx * 12.2, '+x' if sx < 0 else '-x', seed % 5 + 2)
# Screens and signs at the back corners
s.box((-17.2, 11.95, 11.0), (8.2, .5, 9.6), dark, .05, 'screens'); s.mark('cover', -17.2, 11.66, 11.0); s.mark('cover_half', 4.0, 0, 0)
s.quad((-17.2, 11.6, 11.0), 8.0, 8.0, mat('plain', '#ff8ac0', 1, 0, 1.4), obj='x_screen')
s.box((-12.0, 17.0, 10.4), (.5, 6.4, 8.6), dark, .05, 'screens'); s.quad((-11.72, 17.0, 10.4), 6.0, 8.1, mat('plain', '#ffffff', 1, 0, 2.4, 6, F_PRINT), '+x', pic='ad_moon', obj='ads')
s.box((16.6, 11.95, 13.2), (6.6, .5, 8.8), dark, .05, 'screens'); s.quad((16.6, 11.68, 13.2), 6.2, 8.3, mat('plain', '#ffffff', 1, 1, 2.4, 7, F_PRINT), pic='ad_eye', obj='ads')
for i, (x, y, z, h, p, f, g) in enumerate(((12.0, 13.4, 9.0, 7.0, 'tall_karaoke', '-y', 1), (12.0, 20.6, 8.0, 6.0, 'tall_ramen', '-y', 5), (-12.0, 21.8, 9.5, 7.0, 'tall_hotel', '-y', 0), (21.4, 11.7, 9.0, 7.0, 'tall_denki', '-x', 5), (-22.0, 11.6, 9.0, 7.0, 'tall_mahjong', '+x', 1), (-12.0, -13.6, 8.2, 6.0, 'tall_bath', '+y', 5), (12.0, -13.6, 8.6, 6.6, 'tall_hotel', '+y', 0))):
    w = h * .25; t = f in '-y+y'
    s.box((x, y, z), (w + .16 if t else .3, .3 if t else w + .16, h + .16), dark, .03, 'boards')
    for sg in (-1, 1): s.quad((x + (0 if t else sg * .16), y + (sg * .16 if t else 0), z), w, h, mat('plain', '#ffffff', 1, g, 2.8, 8 + i, F_PRINT), ('+y' if sg > 0 else '-y') if t else ('+x' if sg > 0 else '-x'), pic=p, obj='boards')
for sx, sy, c, g in ((-1, 1, '#ff3a9a', 0), (1, 1, '#3ac8ff', 1), (-1, -1, '#8a4aff', 5), (1, -1, '#ff3a9a', 0)):
    a, b = 12.12, 23.2; s.tube([(sx * b, sy * a, 4.32), (sx * a, sy * a, 4.32), (sx * a, sy * b, 4.32)], .045, mat('plain', c, .3, g, 8, 0, F_TUBE), 7, 'lines'); s.tube([(sx * b, sy * a, 4.52), (sx * a, sy * a, 4.52), (sx * a, sy * b, 4.52)], .03, mat('plain', c, .3, g, 6, 3, F_TUBE), 7, 'lines')
# Machines, boxes and bins on the corners
for x, y, f, p in ((-13.4, 11.75, '-y', 'machine_cyan'), (-14.5, 11.75, '-y', 'machine_red'), (13.2, 11.75, '-y', 'machine_red'), (-11.75, 14.2, '+x', 'machine_red'), (11.75, 16.2, '-x', 'machine_cyan')):
    a = {'-y': 0, '+x': math.pi / 2, '-x': -math.pi / 2}[f]
    with s.at(x, y, .13, turn=a): s.box((0, 0, .95), (1.0, .7, 1.9), mat('metal', '#5a5a6c', .8), .03, 'machines'); s.quad((0, -.355, 1.0), .92, 1.75, mat('plain', '#ffffff', .6, 6, 2.6, 8, F_PRINT), pic=p, obj='machines')
for x, y in ((-10.9, 11.2), (11.1, 10.9), (10.7, -11.1), (-11.2, -10.6)): s.lathe([(0, .24), (.7, .27), (.74, .30), (.80, .26)], (x, y, .13), (0, 0, 1), mat('metal', '#4a5a68', .8), 14, 'bins')
for x, y in ((-20.0, 9.6), (19.0, 9.4), (9.4, 19.6)): s.box((x, y, .8), (.9, .5, 1.35), mat('metal', '#48565e', .9), .03, 'cabinets')
# The street goes on at the back: houses and signs that get lost in the haze
for i in range(6):
    for sx in (-1, 1):
        y = 27 + i * 9.5; w = 8.5; h = 12 + (i * 37 + sx * 13) % 17; x = sx * (W + 5.0 + w / 2 + (i % 2) * .6)
        m = mat('concrete', R.choice(['#34304a', '#2c3450', '#3a3048']), .8, aux=120 + i * 7 + (sx > 0) * 3, flags=F_HOUSE)
        s.quad((x - sx * w / 2, y, h / 2), 9.0, h, m, '-x' if sx > 0 else '+x', obj='far'); s.quad((x, y - 4.5, h / 2), w, h, m, obj='far')
        c = ('#ff3a9a', '#3ac8ff', '#ffa040', '#8a4aff')[(i * 3 + (sx > 0)) % 4]; g = (0, 1, 5, 5)[(i * 3 + (sx > 0)) % 4]
        s.box((x - sx * (w / 2 + .55), y - 2 + i % 3, 7.0 + i % 3), (1.1, .2, 4.2), mat('plain', c, .5, g, 2.6, 8 + (i * 5 + (sx > 0)) % 7), .04, 'farsigns'); s.box((x - sx * (w / 2 + .1), y, 2.4), (.2, 8.0, 1.6), mat('plain', ('#ffb070', '#8fe0ff')[i % 2], .5, 6, 1.1, 8 + i), 0, 'farshops')
    s.wire((-W - 5, 27 + i * 9.5, 9), (W + 5, 28 + i * 9.5, 9.5), 1.0, dark, .03, 10)
for x, y, w, h, q in ((-10, 86, 15, 30, 172), (9, 98, 17, 44, 184), (-2, 124, 30, 58, 190), (-30, 110, 18, 40, 201), (30, 104, 18, 36, 215)):
    m = mat('concrete', '#30304a', .8, aux=q, flags=F_HOUSE); s.quad((x, y, h / 2), w, h, m, obj='far')
flat(0, 0, 230, 230, mat('asphalt', '#24242e', .6), -.03, obj='base')
# The other street, left and right
for i in range(5):
    for sx in (-1, 1):
        for sy in (1, -1):
            x = 27.5 + i * 10; h = 11 + (i * 41 + sx * 17 + sy * 5) % 19; m = mat('concrete', R.choice(['#34304a', '#2c3450', '#3a3048']), .8, aux=130 + i * 9 + (sx > 0) * 4 + (sy > 0) * 2, flags=F_HOUSE)
            s.quad((sx * x, sy * 12.4, h / 2), 9.4, h, m, '-y' if sy > 0 else '+y', obj='far2'); s.quad((sx * (x - 4.7), sy * 17, h / 2), 9, h, m, '-x' if sx > 0 else '+x', obj='far2')
            s.box((sx * x, sy * 12.2, 2.4), (8.4, .2, 1.6), mat('plain', ('#ffb070', '#8fe0ff', '#ff8ac8')[(i + (sy > 0)) % 3], .5, 6, 1.0, 8 + i), 0, 'farshops')
            if (i + (sx > 0)) % 2: s.box((sx * (x - 3), sy * 11.8, 7.5), (.2, 1.0, 4.4), mat('plain', ('#ff3a9a', '#3ac8ff', '#ffa040')[i % 3], .5, (0, 1, 5)[i % 3], 2.4, 8 + i), .04, 'farsigns')
for sx in (-1, 1):
    flat(sx * 48, 0, 50, 14, road, -.004, obj='road2'); s.quad((sx * 78, 0, 17), 46, 34, mat('concrete', '#30304a', .8, aux=222 + sx, flags=F_HOUSE), '-x' if sx > 0 else '+x', obj='far2')
for q in ((3.5, 16.3), (3.5, 21.6)): s.mark('car', q[0] - 7 * (q[1] > 20) * 0, q[1], 0)
for x, y, t in ((-3.4, 15.2, 0), (-3.6, 21.0, 0), (-15.4, -3.4, 1), (-21.0, -3.6, 1), (15.4, 3.4, 3), (3.4, -15.4, 2), (20.8, 3.5, 3)): s.mark('car', x, y, t)
for e in ((0, -1, 17), (0, 0, 24), (-7, -9, 11), (7, -9, 11), (0, -13, 8), (0, -15, 13), (-4, -5, 3.0), (5, -6, 2.2), (9, 5, 12), (-9, 5, 12), (0, 9, 14)): s.mark('eye', *e)
s.marks['probe_box'] = [[-10, -10, .5, 10, 10, 2.4, 6, 6, 2]]
s.marks['density'] = {'walk': .6, 'houses': .25, 'roofs': .3, 'far': .12, 'far2': .12, 'road2': .3, 'base': .02}
s.marks['sky'] = [[.8]]
s.finish()
