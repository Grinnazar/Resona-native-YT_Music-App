"""The old bath house "Tsuki no yu": a round pool of glowing water under a glass roof, columns, plants, a neon moon."""
import sys
import os; sys.path.insert(0, os.environ['NEON_TOOLS'])
import importlib, kit; importlib.reload(kit)
from kit import *
DELA = os.environ['NEON_TOOLS'] + '/../../assets/fonts/DelaGothicOne.ttf'
# Lamps: 4 and 6 above the mirrors, 0 the water, 1 neon moon, 2 lanterns, 3 lamps under the rim, 5 signs outside, 7 sky through the roof
s = Set('bath', 11); R = s.rng
wall, wall2, floor, rim = mat('tiles', '#3a4a6c', 1.0), mat('tiles', '#242c4c', 1.0), mat('tiles', '#4a5a70', .8, flags=F_WET), mat('concrete', '#a0a4b4', .5)
dark, frame, brass, wood = mat('plain', '#101018', .8), mat('metal', '#33343f', .8), mat('metal', '#a8824a', .6), mat('wood', '#6a4a34')
P = 3.4   # radius of the pool, middle at 0, 0; water at z = -.22, rim at z = 0
W = 8.2   # walls
# Floor: rings of quads around the pool, big enough for a light map
for r0, r1, n in ((P + .42, 5.6, 24), (5.6, 11.8, 24)):
    for i in range(n):
        a, b = i * math.tau / n, (i + 1) * math.tau / n
        s.add('floor', [(math.cos(a) * r0, math.sin(a) * r0, -.12), (math.cos(a) * r1, math.sin(a) * r1, -.12), (math.cos(b) * r1, math.sin(b) * r1, -.12), (math.cos(b) * r0, math.sin(b) * r0, -.12)], [(0, 1, 2, 3)], floor)
# Rim of the pool in blocks, basin below
for i in range(30):
    a = i * math.tau / 30; b = a + math.tau / 30 * .985; v = []
    for q in (a, b):
        for r_, z in ((P, 0), (P + .42, 0), (P + .42, -.13), (P, -.9)): v.append((math.cos(q) * r_, math.sin(q) * r_, z))
    s.add('rim', v, [(0, 1, 5, 4), (1, 2, 6, 5), (0, 3, 2, 1), (4, 5, 6, 7)], rim)
    s.add('basin', v, [(3, 0, 4, 7)], mat('tiles', '#1a1626', .5))
s.tube([(math.cos(a) * (P - .036), math.sin(a) * (P - .036), -.10) for a in np.linspace(0, math.tau, 72, endpoint=False)], .014, mat('plain', '#ff4fd0', .3, 3, 7, 0, F_TUBE), 6, 'rimlight', closed=True)
# What the water throws at the walls: hidden, only light
s.lathe([(0, .01), (.0, P * .97)], (0, 0, -.2), (0, 0, 1), mat('plain', '#ff3ac0', 1, 0, 2.2), 40, 'x_water', caps=False)
# Walls: eight sides, each with a niche
for k in range(8):
    a = (k + .5) * math.tau / 8 + math.pi / 8
    with s.at(math.sin(a) * W, -math.cos(a) * W, -.12, turn=a + math.pi):
        w = 2 * W * math.tan(math.pi / 8)
        s.quad((0, 0, 1.0), w, 2.0, wall, obj='walls'); s.quad((0, 0, 5.6), w, 1.6, wall2, obj='walls')
        for x in (-1, 1): s.quad((x * (w / 2 - .62), 0, 3.4), 1.24, 2.8, wall, obj='walls')
        s.box((0, -.06, 2.02), (w, .14, .09), brass, .015, 'trim'); s.box((0, -.06, 4.82), (w, .14, .09), brass, .015, 'trim'); s.box((0, -.08, .12), (w, .1, .24), wall2, .01, 'trim')
        s.box((-w / 2, -.12, 3.0), (.42, .42, 6.2), mat('concrete', '#6a7488', .8), .05, 'columns'); s.box((-w / 2, -.12, .2), (.6, .6, .5), rim, .05, 'columns'); s.box((-w / 2, -.12, 6.0), (.62, .62, .34), rim, .06, 'columns')
        # places to wash: a mirror, a lamp above it, a shelf with bottles, a stool
        for j in (-1, 0, 1):
            x = j * 1.78; c = ('#5ae8ff', '#ff5ab8')[(k + j) % 2]
            s.box((x, -.03, 1.16), (.80, .04, .84), frame, .01, 'mirrors'); s.box((x, -.055, 1.16), (.72, .02, .76), mat('plain', '#0a0e16', .16), 0, 'mirrors')
            s.tube([(x - .33, -.10, 1.68), (x + .33, -.10, 1.68)], .015, mat('plain', c, .3, 4 if (k + j) % 2 == 0 else 6, 8, 8 + (k * 3 + j) % 6, F_TUBE), 7, 'stations'); s.box((x, -.05, 1.68), (.74, .06, .05), frame, .008, 'mirrors')
            s.box((x, -.11, .70), (.86, .20, .03), wood, .006, 'shelves')
            for q in range(R.randint(2, 5)):
                w_, h_, x_ = R.uniform(.022, .04), R.uniform(.09, .22), x - .34 + q * .15 + R.uniform(-.03, .03)
                s.lathe([(0, w_), (h_ * .7, w_), (h_ * .82, w_ * .45), (h_, w_ * .45)], (x_, -.11 + R.uniform(-.04, .04), .716), (0, 0, 1), mat('plain', R.choice(['#c8443a', '#e8a04a', '#3a6a88', '#c8a8b8', '#2a3a4a']), .5), 9, 'bottles')
            s.pipe([(x, -.02, .92), (x, -.10, .92), (x, -.10, .86)], .013, brass, seg=6)
            if R.random() < .8: s.lathe([(0, .13), (.24, .15), (.26, .17), (.28, .17)], (x + R.uniform(-.2, .2), -R.uniform(.55, .8), 0), (0, 0, 1), mat('wood', '#8a6040'), 14, 'stools')
            if R.random() < .5: s.lathe([(0, .13), (.02, .14), (.2, .16), (.21, .15), (.03, .12)], (x + .45, -R.uniform(.4, .7), 0), (0, 0, 1), mat('wood', '#b08450'), 14, 'buckets', caps=False)
        # niche with window to the street or dark mirror
        s.quad((0, .55, 3.4), w - 2.4, 2.8, mat('plain', '#04060c', 1.1), obj='niches'); s.box((0, .3, 2.0), (w - 2.4, .6, .06), rim, .01, 'niches'); s.box((0, .3, 4.8), (w - 2.4, .6, .06), wall2, .01, 'niches')
        for x in (-1, 1): s.quad((x * (w / 2 - 1.24), .28, 3.4), .56, 2.8, wall2, '-x' if x > 0 else '+x', obj='niches')
        for x in np.linspace(-1, 1, 5)[1:-1]: s.box((x * (w / 2 - 1.24), .5, 3.4), (.05, .05, 2.8), frame, 0, 'niches')
        s.box((0, .5, 3.9), (w - 2.4, .05, .05), frame, 0, 'niches')
        # behind the panes the lights of the street, far away and out of focus
        if k in (0, 3, 4, 6):
            for q in range(4): s.box((R.uniform(-1.7, 1.7), .545, R.uniform(2.5, 4.4)), (.05, .01, R.uniform(.3, .9)), mat('plain', R.choice(['#ff3a90', '#3ab8ff', '#8a4aff']), .5, 5, 1.2, 10 + k % 3), obj='outside')
        # eyes live in these dark places: ledge, plants, pipes
        s.mark('ledge', *(0, .15, 2.06)); s.mark('ledge', *(-.9, .15, 2.06)); s.mark('ledge', *(.95, .15, 2.06))
        s.pipe([(w / 2 - .3, -.09, 0), (w / 2 - .3, -.09, 5.4), (w / 2 - 1.6, -.09, 5.55), (-w / 2 + .3, -.09, 5.55)], .045, brass, clips=frame, seg=8)
        if k % 2 == 0:
            for t in range(7):
                q = R.uniform(-1.6, 1.6); l = R.uniform(.5, 1.5); s.tube([(q, .2, 4.7), (q + R.uniform(-.1, .1), .05, 4.7 - l * .5), (q + R.uniform(-.2, .2), -.02, 4.7 - l)], .012, mat('leather', '#1f4a34', 1), 4, 'vines', r2=.004)
                for u in range(int(l * 9)):
                    z = 4.7 - u / 9; e = R.uniform(-.09, .09); s.quad((q + e, .1 - u * .012, z), .10, .07, mat('leather', R.choice(['#2a6a48', '#1f4a34', '#3a7a4a']), .9, flags=F_SOFT), turn=R.uniform(-1, 1), tilt=R.uniform(-.6, .6), obj='leaves')
# Roof: ribs of steel, glass between them, open to the sky in the middle
for k in range(16):
    a = k * math.tau / 16; p = [(math.sin(a) * r_, -math.cos(a) * r_, z) for r_, z in ((8.6, 6.1), (7.2, 7.3), (5.0, 8.4), (2.6, 9.0), (1.0, 9.15))]; s.tube(p, .06, frame, 6, 'roof')
for r_, z in ((7.2, 7.3), (5.0, 8.4), (2.6, 9.0), (1.0, 9.15)): s.tube([(math.sin(a) * r_, -math.cos(a) * r_, z) for a in np.linspace(0, math.tau, 48, endpoint=False)], .035, frame, 6, 'roof', closed=True)
# The neon moon hangs over the water: a crescent of tubes, with the name of the house
def crescent(r, r2, off, n=60):
    a = math.acos((r * r - r2 * r2 + off * off) / (2 * r * off)); b = math.acos((r2 * r2 - r * r + off * off) / (2 * r2 * off)) if abs((r2 * r2 - r * r + off * off) / (2 * r2 * off)) <= 1 else 0
    o = [(math.cos(t) * r, math.sin(t) * r) for t in np.linspace(a, math.tau - a, n)]; i = [(off + -math.cos(t) * r2, math.sin(t) * r2) for t in np.linspace(-b, b, n)]
    return o + i
c = crescent(1.35, 1.15, .72); s.tube([(x, 3.0, z + 4.1) for x, z in c], .035, mat('plain', '#ffe08a', .3, 1, 11, 1, F_TUBE), 8, 'moon', closed=True)
c = crescent(1.12, 1.0, .60); s.tube([(x + .02, 2.98, z + 4.1) for x, z in c], .018, mat('plain', '#ff9a3a', .3, 1, 9, 1, F_TUBE), 7, 'moon', closed=True)
s.letters('月の湯', (.95, 3.0, 3.72), .62, DELA, r=.012, group=1, power=9, aux0=2, color='#5ae8ff', obj='name')
for x, z in ((1.75, 5.1), (2.2, 4.6), (.9, 5.3)): 
    q = [(x + math.cos(t) * (.13 if i % 2 else .05), 3.0, z + math.sin(t) * (.13 if i % 2 else .05)) for i, t in enumerate(np.linspace(0, math.tau, 8, endpoint=False))]; s.tube(q, .010, mat('plain', '#fff2c0', .3, 1, 8, 5, F_TUBE), 6, 'stars', closed=True)
for x in (-1.0, 1.0, 2.4): s.wire((x, 3.0, 8.6), (x, 3.0, 5.0 if x < 2 else 4.6), 0, dark, .008, 3)
s.mark('moon', 0, 3.0, 4.1)
# Paper lanterns at different heights, benches, buckets, towels
for i in range(7):
    a = i * math.tau / 7 + .5; r_ = 5.6 + (i % 2) * .8; z = 3.1 + (i * 37 % 5) * .32; x, y = math.sin(a) * r_, -math.cos(a) * r_
    s.lathe([(-.31, .11)] + [(math.sin(q) * .31, .105 + .2 * math.cos(q) * (1 if j % 2 else .965)) for j, q in enumerate(np.linspace(-1.35, 1.35, 17))] + [(.31, .11)], (x, y, z), (0, 0, 1), mat('leather', '#ff9a58', 1, 2, 3.2, 8 + i % 5), 28, 'lanterns'); s.cyl((x, y, z + .30), (x, y, z + .35), .12, dark, 20, 'lanterns'); s.cyl((x, y, z - .35), (x, y, z - .30), .12, dark, 20, 'lanterns'); s.wire((x, y, z + .3), (x, y, 8.0), 0, dark, .007, 3); s.mark('lantern', x, y, z)
for a in (.9, 2.5, 4.1, 5.5):
    with s.at(math.sin(a) * 6.6, -math.cos(a) * 6.6, -.12, turn=a):
        s.box((0, 0, .42), (1.8, .42, .06), wood, .015, 'bench'); [s.box((x, 0, .2), (.06, .36, .4), wood, .01, 'bench') for x in (-.75, .75)]
        s.lathe([(0, .13), (.02, .14), (.2, .16), (.21, .15), (.03, .12)], (.3, 0, .45), (0, 0, 1), mat('wood', '#b08450'), 16, 'buckets', caps=False); s.box((-.3, 0, .49), (.42, .28, .08), mat('leather', R.choice(['#d8c8d0', '#5a88a8', '#c05a7a']), 1.2), .03, 'towels')
for e in ((0, -6.8, 1.2), (4.5, -4.5, 1.6), (-4.5, -4.5, .5), (0, -4.2, .25), (1.2, -4.3, .3), (-5, 2, 2.5), (5, 2, 2.0), (0, -5, 3.5)): s.mark('eye', *e)
s.mark('mirror', 0, 0, -.22)
s.marks['probe_box'] = [[-5.5, -5.5, .0, 5.5, 5.5, 1.6, 7, 7, 2]]
s.marks['sky'] = [[.8]]
s.finish()
