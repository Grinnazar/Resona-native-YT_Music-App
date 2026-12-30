"""The canyon between the towers of Otomachi, seen from high above the street. It runs along y; the camera flies at z 20 .. 60."""
import sys, math
import os; sys.path.insert(0, os.environ['NEON_TOOLS'])
import importlib, kit; importlib.reload(kit)
from kit import *
DELA = os.environ['NEON_TOOLS'] + '/../../assets/fonts/DelaGothicOne.ttf'
# Lamps: 0 pink signs, 1 cyan signs, 2 warm lamps, 3 light of the street far below, 4 the great screen, 5 violet lines, 6 beacons and crowns, 7 sky
s = Set('canyon', 21); R = s.rng
FLOOR, LOW = 3.2, -26
dark, frame, steel = mat('concrete', '#2c2e3a', .9), mat('metal', '#2a2b36', .8), mat('metal', '#7c8090', .7)
seeds = iter(range(1, 120))
line = lambda c, g, p=7, a=0: mat('plain', c, .3, g, p, a, F_TUBE)
SIDE = {}; FAR = 0


def slab_edges(w, d, z0, z1, m, each=1, out=.55, h=.30):
    z = z0
    while z < z1:
        s.box((0, d / 2 - out / 2, z), (w + out * 2, d + out, h), m, 0, 'slabs', skip='k'); z += FLOOR * each


def antenna(x, y, z, h):
    s.tube([(x, y, z), (x, y, z + h)], .10, frame, 5, 'masts', r2=.03)
    for q in (.35, .6, .8): s.box((x, y, z + h * q), (1.4 * (1 - q) + .3, .06, .06), frame, 0, 'masts')
    s.ball((x, y, z + h), .16, mat('plain', '#ff3a30', .3, 6, 14, 1 + R.randrange(5)), 6, 'beacons')


def roof(w, d, z):
    s.box((0, d / 2, z + .5), (w + .3, d + .3, 1.0), dark, 0, 'roofs', skip='kb')
    for _ in range(R.randint(2, 5)):
        a, b, h = R.uniform(1.5, w * .4), R.uniform(1.5, d * .4), R.uniform(1.2, 4.5); s.box((R.uniform(-w / 2 + a / 2, w / 2 - a / 2), R.uniform(b / 2, d * .7), z + 1 + h / 2), (a, b, h), R.choice([dark, frame, steel]), .06, 'roofs', skip='b')
    for _ in range(R.randint(1, 3)): antenna(R.uniform(-w * .4, w * .4), R.uniform(1, d * .5), z + 1, R.uniform(5, 14))


def tower(w, d, top, style):
    """In front is -y. Its number tells the shader which windows it has."""
    n = next(seeds); col = R.choice(['#3a3d52', '#4a4458', '#34424e', '#50485a', '#3e3a4c'])
    house = mat(R.choice(['concrete', 'plaster', 'concrete']), col, .8, aux=n, flags=F_HOUSE)
    H = top - LOW; mid = (top + LOW) / 2
    if style == 0:      # floors that stand out like shelves
        s.box((0, d / 2 + .4, mid), (w - .8, d, H), house, 0, 'houses', skip='kb'); slab_edges(w - .8, d, LOW + 6, top, dark)
        for z in range(int(LOW) + 12, int(top), 32): s.box((0, -.17, z + .03), (w - .4, .05, .10), line(('#b45aff', '#5ae8ff')[n % 2], (5, 1)[n % 2], 6), 0, 'lines')
        roof(w, d, top)
    elif style == 1:    # fins, a set-back upper part and a crown of light
        cut = LOW + H * R.uniform(.55, .75); w2, d2 = w * .7, d * .75
        s.box((0, d / 2, (cut + LOW) / 2), (w, d, cut - LOW), house, 0, 'houses', skip='kb'); s.box((0, d / 2 + 1, (cut + top) / 2), (w2, d2, top - cut), house, 0, 'houses', skip='kb')
        for i in range(int(w / 2.1) + 1): s.box((-w / 2 + i * w / int(w / 2.1), -.35, (cut + LOW) / 2), (.24, .75, cut - LOW + 1.2), dark, 0, 'fins', skip='kb')
        for i in range(int(d / 2.6) + 1): s.box((-w / 2 - .3, i * d / int(d / 2.6), (cut + LOW) / 2), (.7, .24, cut - LOW + 1.2), dark, 0, 'fins', skip='rb'); s.box((w / 2 + .3, i * d / int(d / 2.6), (cut + LOW) / 2), (.7, .24, cut - LOW + 1.2), dark, 0, 'fins', skip='lb')
        s.box((0, d / 2, cut + .3), (w + 1.4, d + 1.4, .8), frame, .08, 'slabs', skip='k'); s.tube([(-w / 2 - .74, d, cut + .1), (-w / 2 - .74, -.76, cut + .1), (w / 2 + .74, -.76, cut + .1), (w / 2 + .74, d, cut + .1)], .10, line('#5ae8ff', 6, 8), 6, 'lines')
        with s.at(0, 1 + (d - d2) / 2, 0): roof(w2, d2, top)
    elif style == 2:    # living cells, each hung onto the core like in a tower of old
        s.box((0, d / 2 + .9, mid), (w - 1.6, d, H), dark, 0, 'houses', skip='kb')
        nx, cw = int(w / 3.0), w / int(w / 3.0)
        for i in range(nx):
            for j in range(int(H / 2.75)):
                if R.random() < .14: continue
                z = LOW + 1.4 + j * 2.75; x = -w / 2 + (i + .5) * cw; o = R.choice([0, .25, .5]); m = mat('plaster', R.choice(['#6a6878', '#565566', '#7a7486', '#4c4f60']), .9)
                fine = 2 < z < 62 and FAR < 74
                s.box((x, .4 - o, z), (cw - .35, 2.4, 2.4), m, .10 if fine and FAR < 40 and z > 8 else 0, 'cells', skip='k')
                if R.random() < .82:
                    q = [(x + math.cos(t) * .62, -.82 - o, z + math.sin(t) * .62) for t in np.linspace(0, math.tau, 12, endpoint=False)]
                    if fine: s.lathe([(0, .76), (.05, .72), (.05, .60)], (x, -.80 - o, z), (0, -1, 0), frame, 12, 'cells', caps=False)
                    s.add('portholes', q, [tuple(range(12))], mat('plain', ('#ffb060', '#5ad8ff', '#ff5ab0')[i % 3 if n % 2 else (j // 5) % 3], .4, 2 if (i + j) % 5 == 0 else (0, 1, 5)[n % 3], 3.0, 16 * (i % 8) + 1 if (i + j) % 5 else 9 + (i + j) % 6, F_BAR if (i + j) % 5 else 0))
        roof(w - 1.6, d, top)
    else:               # works: ducts, tanks, stairs, slits of light
        s.box((0, d / 2 + 1.0, mid), (w - 1.5, d, H), house, 0, 'houses', skip='kb')
        for i in range(5):
            x = R.uniform(-w / 2 + 1, w / 2 - 1); r = R.choice([.35, .5, .8]); s.tube([(x, .4 - r, LOW), (x, .4 - r, top - R.uniform(2, 30))], r, R.choice([steel, frame, mat('rust', '#8a6a5a', .9)]), 12, 'ducts')
            for z in np.arange(LOW + R.uniform(0, 9), top - 30, 9.0): s.cyl((x, .4 - r, z), (x, .4 - r, z + .35), r * 1.18, frame, 12, 'ducts')
        z = LOW + 8
        while z < top - 6:
            a, h = R.uniform(3, w * .7), R.uniform(2.6, 8); x = R.uniform(-(w - a) / 2, (w - a) / 2); o = R.uniform(.6, 2.2)
            s.box((x, .9 - o / 2, z + h / 2), (a, o, h), R.choice([dark, frame, mat('shutter', '#4a4c5c', .9)]), .08, 'works', skip='k')
            if R.random() < .6: s.box((x, .9 - o - .02, z + h * R.choice([.25, .5, .8])), (a * .86, .06, .14), line(R.choice(['#ff8a3a', '#ff4fa8', '#5ae8ff']), R.choice([2, 0, 1]), 7), 0, 'lines')
            z += h + R.uniform(.4, 5)
        for j in range(int(H / 6)): s.box((-w / 2 + 1.1, -.5, LOW + j * 6), (1.9, 1.4, .10), steel, 0, 'stairs'); s.tube([(-w / 2 + .3, -1.1, LOW + j * 6), (-w / 2 + 1.9, -1.1, LOW + j * 6 + 6)], .05, steel, 4, 'stairs')
        roof(w - 1.5, d, top)
    # boxes for cold air, everywhere where people live
    for _ in range(int(H / 6)): s.box((R.uniform(-w * .45, w * .45), -.35, R.uniform(LOW + 10, top - 4)), (1.0, .7, .8), R.choice([steel, frame]), 0, 'coolers', skip='k')


def words(text, x, y, z, size, color, group, aux, back=True):
    """Letters under each other, looking down the canyon."""
    n = len(text); st = size * 1.12
    if back: 
        s.box((x, y + .30, z - (n - 1) * st / 2), (size * 1.3, .42, n * st + size * .3), mat('metal', '#1a1a24', .8), .06, 'panels')
        for q in (-1, 1): s.tube([(x + q * size * .68, y + .06, z + size * .62), (x + q * size * .68, y + .06, z - (n - .38) * st)], .05, line(color, group, 5, aux), 5, 'frames')
    for i, c in enumerate(text): s.letters(c, (x, y, z - i * st - size * .38), size, DELA, r=size * .024, face=color, group=group, power=8, color=color, aux0=aux + i, obj='words', fine=.9 if y < 60 else .55)


def print_sign(pic, x, y, z, w, h, group, aux, turn=0.0, power=1.9, legs=0):
    with s.at(x, y, z, turn=turn):
        s.box((0, .22, 0), (w + .4, .36, h + .4), frame, .05, 'panels'); s.quad((0, .02, 0), w, h, mat('plain', '#ffffff', .5, group, power, aux, F_PRINT), pic=pic, obj='prints')
        for q in range(legs): s.tube([(-w / 2 + (q + .5) * w / legs, .4, -h / 2), (-w / 2 + (q + .5) * w / legs, 1.6, -h / 2 - 2.4)], .12, frame, 5, 'legs')


def bridge(y, z, kind):
    L = 34
    s.box((0, y, z), (L, 3.6, .55), dark, .06, 'bridges')
    for q in (-1, 1): s.tube([(-L / 2, y + q * 1.84, z - .16), (L / 2, y + q * 1.84, z - .16)], .075, line(('#ffb45a', '#5ae8ff')[kind], (2, 1)[kind], 9, 0), 6, 'lines')
    n = 15
    if kind == 0:   # open, with railings and lamps
        for q in (-1, 1):
            for h in (.75, 1.25): s.tube([(-L / 2, y + q * 1.7, z + h), (L / 2, y + q * 1.7, z + h)], .035, steel, 5, 'rails')
            for i in range(n * 2 + 1): s.box((-L / 2 + i * L / n / 2, y + q * 1.7, z + .75), (.05, .05, 1.0), steel, 0, 'rails')
            for i in range(6): x = -L / 2 + (i + .5) * L / 6; s.tube([(x, y + q * 1.7, z + .2), (x, y + q * 1.7, z + 3.2), (x, y + q * 1.1, z + 3.4)], .05, frame, 5, 'rails'); s.box((x, y + q * 1.0, z + 3.36), (.16, .5, .08), mat('plain', '#ffd0a0', .4, 2, 16, 9 + i), 0, 'bridge_lamps')
    else:           # a closed corridor of glass, lit from within
        s.box((0, y, z + 3.3), (L, 3.6, .3), dark, .05, 'bridges'); s.box((0, y, z + 3.12), (L, .5, .06), mat('plain', '#c8f0ff', .4, 1, 7), 0, 'bridge_lamps')
        for q in (-1, 1):
            for i in range(n): 
                x0, x1 = -L / 2 + i * L / n, -L / 2 + (i + 1) * L / n
                s.tube([(x0, y + q * 1.78, z + .3), (x0, y + q * 1.78, z + 3.2)], .07, steel, 5, 'truss'); s.tube([(x0, y + q * 1.78, z + (.3 if i % 2 else 3.2)), (x1, y + q * 1.78, z + (3.2 if i % 2 else .3))], .06, steel, 5, 'truss')
        s.mark('walk', -L / 2, y, z + .28); s.mark('walk', L / 2, y, z + .28)
    for x in (-15.6, 15.6): s.box((x, y, z - 1.4), (3.0, 3.0, 2.6), frame, .1, 'bridges')


# ---------------------------------------------------------------- the two rows of towers
for sgn in (-1, 1):
    y, i = -34, 0
    while y < 236:
        w = R.uniform(17, 26); d = 20; x = sgn * (13.4 + R.choice([0, .8, 2.2, 3.6])); top = R.uniform(58, 100) + (y > 60) * R.uniform(0, 45)
        style = [2, 0, 3, 1, 0, 2, 1, 3, 0, 1, 2, 0][(i + (sgn > 0) * 5) % 12]
        FAR = y
        with s.at(x, y + w / 2, 0, turn=sgn * -math.pi / 2): tower(w, d, top, style)
        s.mark('roof', x + sgn * 7, y + w / 2, top + 1.2); SIDE[sgn, i] = (x, y, w, top); y += w + R.uniform(1.2, 4.5); i += 1
# the street far below: only light
s.quad((0, 100, LOW - 1), 30, 320, mat('plain', '#ff8a5a', 1, 3, 1.1), '+z', obj='x_street')
s.quad((0, 100, LOW - .5), 28, 300, mat('asphalt', '#40404c', .6), '+z', obj='street')
# ---------------------------------------------------------------- the great house at the end, with a screen
with s.at(0, 250, 0):
    m = mat('concrete', '#3c3a50', .8, aux=119, flags=F_HOUSE)
    s.box((0, 15, 46), (46, 30, 150), m, 0, 'houses', skip='kb'); s.box((0, 14, 128), (30, 26, 40), m, 0, 'houses', skip='kb')
    for x in (-23.4, 23.4): s.box((x, 14, 46), (1.6, 31, 152), dark, .1, 'fins')
    s.box((0, -.6, 52), (33, 1.4, 33), frame, .2, 'panels'); s.mark('cover', 0, -1.4, 52); s.mark('cover_half', 15.4, 0, 0)
    for r in (17.4, 18.4): s.tube([(-r, -1.5, 52 - r), (r, -1.5, 52 - r), (r, -1.5, 52 + r), (-r, -1.5, 52 + r)], .22, line('#b45aff', 5, 8), 6, 'lines', closed=True)
    s.quad((0, -1.6, 52), 30, 30, mat('plain', '#ffffff', 1, 4, 1.0), obj='x_screen')
    antenna(0, 10, 148, 34); s.box((0, 0, 147.6), (31, 1, .5), line('#5ae8ff', 6, 8), 0, 'lines')
# ---------------------------------------------------------------- bridges, track, cables
bridge(41, 17, 0); bridge(77, 47, 1); bridge(118, 22, 1); bridge(158, 58, 0); bridge(196, 30, 1)
s.box((6.6, 100, 9.0), (1.1, 300, 1.3), mat('concrete', '#54566a', .8), .08, 'track'); s.box((6.6, 100, 8.28), (.5, 300, .10), line('#b45aff', 5, 6), 0, 'lines')
for y in range(-30, 236, 19): s.box((10.6, y, 8.6), (8.6, 1.0, .9), frame, .08, 'track'); s.box((6.6, y, 8.4), (2.2, 1.3, 1.3), frame, .08, 'track')
s.mark('track', 6.6, -40, 9.7); s.mark('track', 6.6, 236, 9.7)
for k in range(16):
    y0, z0 = R.uniform(8, 200), R.uniform(6, 60); s.wire((-13, y0, z0), (13, y0 + R.uniform(-7, 7), z0 + R.uniform(-5, 5)), R.uniform(1, 3), mat('plain', '#0a0a10', 1), .045, 16, 'cables', 4)
# ---------------------------------------------------------------- signs
P, C, V, G = '#ff4fb0', '#4adcff', '#b06aff', '#ffb45a'
words('音町電波', -10.9, 17, 47, 3.0, P, 0, 1); words('未来', 11.2, 31, 38, 3.4, C, 1, 1); words('ネオン', -11.2, 56, 44, 2.7, G, 2, 1)
words('夜光虫', 10.8, 66, 50, 3.2, P, 0, 5); words('音楽', -10.6, 92, 34, 3.6, V, 5, 1); words('夢', 10.8, 104, 42, 4.2, C, 1, 4)
words('猫', -11.0, 133, 44, 4.4, P, 0, 9); words('ラジオ', 11.0, 144, 56, 3.4, G, 2, 5); words('心音', -10.8, 178, 40, 4.0, C, 1, 7)
for pic, x, y, z, w, h, g, a in (('tall_karaoke', 11.4, 10, 31, 2.4, 9.6, 0, 9), ('tall_ramen', -11.4, 34, 25, 2.2, 8.8, 2, 9), ('tall_hotel', 11.6, 48, 26, 2.2, 8.8, 5, 10), ('tall_denki', -11.6, 71, 24, 2.4, 9.6, 1, 11),
                                 ('tall_mahjong', 11.6, 88, 28, 2.2, 8.8, 0, 12), ('tall_bath', -11.4, 111, 28, 2.4, 9.6, 1, 12), ('tall_karaoke', -11.6, 156, 30, 2.6, 10.4, 0, 13), ('tall_hotel', 11.4, 170, 32, 2.6, 10.4, 5, 14)): print_sign(pic, x, y, z, w, h, g, a)
print_sign('ad_eye', -12.0, 27, 34, 8.4, 11.2, 0, 14, turn=.62, power=1.5, legs=3); print_sign('ad_moon', 12.2, 57, 33, 9.0, 12.0, 5, 13, turn=-.62, power=1.6, legs=3)
print_sign('ad_eye', 12.2, 126, 40, 10.5, 14, 1, 12, turn=-.6, power=1.5, legs=3); print_sign('ad_moon', -12.4, 147, 28, 9.8, 13, 0, 11, turn=.6, power=1.5, legs=3)
print_sign('sign_game', -11.5, 45, 58, 9, 2.2, 1, 9, turn=.5, power=2.2); print_sign('sign_cafe', 11.8, 82, 18, 8, 2.0, 2, 10, turn=-.5, power=2.2); print_sign('station', 9.2, 20, 14.6, 7, 2.1, 6, 0, turn=-.35, power=2.0)
# ---------------------------------------------------------------- the ledge with the cat, and a place to land
s.box((-3.4, -7.4, 27.0), (5.2, 4.2, .5), mat('concrete', '#5a5c6c', .9), .05, 'ledge'); s.box((-3.4, -5.45, 27.45), (5.2, .34, .5), mat('concrete', '#6a6c7c', .9), .04, 'ledge'); s.box((-3.4, -7.4, 26.0), (.7, 4.2, 1.6), frame, .05, 'ledge'); s.box((-8.6, -7.4, 26.6), (6, 3.6, .9), frame, .05, 'ledge')
s.tube([(-6.0, -5.23, 27.16), (-.8, -5.23, 27.16)], .025, line('#ff4fb0', 0, 7), 6, 'lines'); s.pipe([(-5.8, -5.7, 27.2), (-5.8, -5.7, 28.6), (-5.8, -5.3, 28.8)], .05, frame, 'ledge'); s.mark('cat', -2.35, -5.45, 27.70)
s.lathe([(0, 3.2), (.14, 4.4), (.5, 4.5), (.52, 4.2), (.46, 4.1)], (-9.6, 66, 30), (0, 0, 1), dark, 36, 'pad'); s.tube([(-9.6 + math.cos(a) * 4.56, 66 + math.sin(a) * 4.56, 30.3) for a in np.linspace(0, math.tau, 48, endpoint=False)], .07, line('#ffb45a', 2, 9), 6, 'lines', closed=True); s.mark('pad', -9.6, 66, 30.5)
for e in ((0, -9, 29), (2, 10, 34), (-2, 10, 26), (0, 30, 30), (3, 50, 38), (-3, 50, 24), (0, 72, 32), (2, 95, 40), (-2, 95, 26), (0, 120, 34), (0, 145, 36), (0, 60, 60), (0, 110, 62)): s.mark('eye', *e)
s.marks['probe_box'] = [[-9, -8, 8, 9, 172, 62, 4, 13, 5]]
s.marks['sky'] = [[1.0]]; s.marks['no_mirror'] = [[1]]
for k_, v_ in sorted(s.parts.items(), key=lambda q: -sum(len(f) for _, f, *_ in q[1]))[:9]: print(k_, sum(len(f) for _, f, *_ in v_), end=' | ')
print(); s.finish()
