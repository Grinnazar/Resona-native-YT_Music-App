"""Otomachi 3-chome: ramen stall, alley, record shop, shuttered house. The street runs along x, houses look towards -y."""
import sys, math, os
import os; sys.path.insert(0, os.environ['NEON_TOOLS'])
import importlib, kit; importlib.reload(kit)
from kit import *

URW = '/usr/share/fonts/urw-base35/URWGothic-Demi.otf'
DELA = os.environ['NEON_TOOLS'] + '/../../assets/fonts/DelaGothicOne.ttf'
# Lamps: 0 big sign, 1 second line, 2 shop, 3 machines, 4 ramen, 5 alley and side signs, 6 street lamps, 7 sky
s = Set('street', 7); R = s.rng
dark, frame, steel = mat('plaster', '#4a4658'), mat('metal', '#3a3a48', .8), mat('metal', '#8a8c98', .7)
black, rubber, cream = mat('plain', '#17161d', .7), mat('plain', '#0f0e14', 1.2), mat('plaster', '#c9bfae')
wood, wood2 = mat('wood', '#7a5236'), mat('wood', '#4c3226')

# ---------------------------------------------------------------- ground
road, walk = mat('asphalt', '#5a5a66', .55, flags=F_WET), mat('pavers', '#77747f', .7, flags=F_WET)
s.quad((0, -9.6, 0), 46, 14, road, '+z', obj='road')
for i in range(23):
    s.box((-22 + i * 2, -2.55, .06), (1.98, .18, .15), mat('concrete', '#8d8a90', .8), .02, 'curb')
s.quad((-12.9, -1.23, .125), 19.8, 2.46, walk, '+z', obj='walk'); s.quad((11.3, -1.23, .125), 23.4, 2.46, walk, '+z', obj='walk')
s.quad((-1.7, -1.23, .125), 2.6, 2.46, walk, '+z', obj='walk')
s.quad((-1.7, 9, .02), 2.7, 18, mat('asphalt', '#54545e', .5, flags=F_WET), '+z', obj='alley_floor'); s.box((-1.7, 0, .06), (2.6, .12, .12), mat('concrete', '#77747c'), .02, 'curb')
s.quad((3.2, -5.2, .006), 1.5, 3.4, mat('plain', '#ffffff', .8, flags=F_PRINT | F_WET | F_PAINT), '+z', 'stop', obj='paint')
for i in range(7): s.quad((-9.4 + i * .95, -6.6, .006), .5, 3.6, mat('asphalt', '#c8c8c4', .6, flags=F_WET), '+z', obj='paint')
for x, y, r in ((-3.9, -4.4, .36), (7.2, -5.6, .36)):
    s.lathe([(0, r), (.012, r), (.014, r * .9), (.008, r * .88)], (x, y, 0), (0, 0, 1), mat('metal', '#55555e', .6), 28, 'manhole')
    for k in range(5): s.box((x, y - .22 + k * .11, .014), (r * 1.3, .03, .012), black, 0, 'manhole')
s.mark('steam', -3.9, -4.4, 0)
s.box((5.2, -2.72, .02), (.8, .26, .05), frame, .01, 'drain')
for k in range(9): s.box((4.85 + k * .087, -2.72, .05), (.03, .22, .02), steel, 0, 'drain')

# ---------------------------------------------------------------- record shop, x -0.4 .. 7.0
W0, W1, H1 = -.4, 7.0, 3.05
pink = mat('tiles', '#d8369c', 1.0)
s.box((3.3, .25, 1.55), (.01, .01, .01), black)
# wall around window and door
tile = mat('tiles', '#23364a', 1.0)
s.box((-.2, .1, 1.6), (.4, .5, 3.2), dark, .01, 'shop'); s.box((6.8, .1, 1.6), (.4, .5, 3.2), dark, .01, 'shop'); s.box((4.05, .1, 1.6), (.35, .5, 3.2), dark, .01, 'shop')
s.box((1.95, -.08, .42), (3.9, .62, .6), tile, .02, 'shop'); s.box((1.95, -.14, .74), (4.0, .76, .06), frame, .015, 'shop')
s.box((3.3, .08, 3.12), (7.4, .56, .16), frame, .02, 'shop'); s.box((3.3, .3, 5.6), (7.4, .3, 1.0), dark, 0, 'shop')
# big sign: tiled panel with frame, lamps on goosenecks
s.box((3.3, -.12, 4.15), (7.2, .34, 1.9), pink, .03, 'sign_box')
for z in (3.2, 5.12): s.box((3.3, -.16, z), (7.36, .46, .09), frame, .02, 'sign_box')
for x in (-.32, 6.92): s.box((x, -.16, 4.15), (.09, .46, 1.9), frame, .02, 'sign_box')
s.letters('RESONA', (3.3, -.33, 4.06), 1.28, URW, r=.026, face='#ff9ae0', aux0=1, group=0, power=9, color='#ff4fc8', obj='big')
s.letters('RECORDS', (3.3, -.33, 3.42), .56, URW, r=.014, face='#7fe9ff', aux0=7, group=1, power=9, color='#35dcff', obj='small', space=1.25, same=True)
for x in (.7, 5.9):
    s.pipe([(x, -.2, 5.15), (x, -.2, 5.55), (x, -.75, 5.62), (x, -.86, 5.44)], .018, frame, 'goose')
    s.lathe([(0, .035), (.05, .05), (.15, .17), (.165, .172)], (x, -.84, 5.47), (0, -.35, -1), mat('metal', '#7a2a5a', .6), 18, 'goose', caps=False)
    s.ball((x, -.885, 5.33), .05, mat('plain', '#ffe0c8', group=6, power=30), 10, 'goose')
    s.mark('gooselamp', x, -.9, 5.3)
# sign over the door, awning over the window
s.box((5.4, -.2, 2.86), (2.7, .2, .44), frame, .02, 'door_sign'); s.quad((5.4, -.305, 2.86), 2.6, .36, mat('plain', '#ffffff', .6, 1, 1.7, 0, F_PRINT), pic='sign_records', obj='door_sign')
aw = [mat('leather', '#b0287e', 1.1), mat('leather', '#3a1a50', 1.1)]
for i in range(20):
    x = .0 + i * .2
    s.add('awning', [(x, -.2, 3.04), (x + .2, -.2, 3.04), (x + .2, -.98, 2.72), (x, -.98, 2.72)], [(0, 3, 2, 1)], aw[i % 2]); s.add('awning', [(x, -.98, 2.72), (x + .2, -.98, 2.72), (x + .2, -.99, 2.60), (x + .1, -1.0, 2.565), (x, -.99, 2.60)], [(0, 4, 3, 2, 1)], aw[i % 2])
    s.add('awning', [(x, -.2, 3.02), (x + .2, -.2, 3.02), (x + .2, -.97, 2.70), (x, -.97, 2.70)], [(0, 1, 2, 3)], black)
for x in (.05, 2.0, 3.95): s.pipe([(x, -.2, 2.72), (x, -.95, 2.72)], .012, steel, 'awning')
# window
fr = mat('metal', '#5a2a4a', .7)
for x in (.0, 1.3, 2.6, 3.9): s.box((x, -.32, 1.72), (.07, .09, 1.92), fr, .012, 'window')
for z in (.79, 2.66): s.box((1.95, -.32, z), (3.97, .1, .07), fr, .012, 'window')
glass = mat('plain', '#9fc8e0', .1, flags=F_GLASS)
for x in (.65, 1.95, 3.25): s.quad((x, -.32, 1.72), 1.23, 1.8, glass, obj='glass')
s.quad((.46, -.345, 2.1), .54, .8, mat('plain', '#ffffff', .8, flags=F_PRINT), pic='poster_live', obj='posters'); s.quad((3.42, -.345, 1.3), .5, .24, mat('plain', '#ffffff', .8, flags=F_PRINT), pic='price', obj='posters', turn=.05)
# inside
inner, floor = mat('plaster', '#e7c9d6'), mat('wood', '#8a5a48')
s.quad((3.3, 4.2, 1.6), 7.2, 3.2, inner, obj='inside'); s.quad((-.02, 2.1, 1.6), 4.4, 3.2, inner, '+x', obj='inside'); s.quad((6.62, 2.1, 1.6), 4.4, 3.2, inner, '-x', obj='inside')
s.quad((3.3, 2.1, .14), 7.2, 4.4, floor, '+z', obj='inside'); s.quad((3.3, 2.1, 3.03), 7.2, 4.4, mat('plaster', '#b8a8b4'), '-z', obj='inside')
for x, l in ((1.6, 2.6), (5.0, 1.6)):
    s.box((x, 1.2, 2.96), (l, .16, .06), frame, .01, 'inside'); s.cyl((x - l / 2 + .05, 1.2, 2.9), (x + l / 2 - .05, 1.2, 2.9), .022, mat('plain', '#ffd0ea', group=2, power=22), 10, 'tubes')
    s.box((x, 3.0, 2.96), (l, .16, .06), frame, .01, 'inside'); s.cyl((x - l / 2 + .05, 3.0, 2.9), (x + l / 2 - .05, 3.0, 2.9), .022, mat('plain', '#ffd0ea', group=2, power=22), 10, 'tubes')
pr = mat('plain', '#ffffff', .8, flags=F_PRINT)
def shelf(x0, x1, y, z0, rows, dy=.0, step=.36, face='-y'):
    for r_ in range(rows):
        z = z0 + r_ * .44
        s.box(((x0 + x1) / 2, y + .02, z - .19), (x1 - x0, .2, .03), wood, .005, 'shelves')
        n = int((x1 - x0) / step)
        for i in range(n):
            if R.random() < .07: continue
            x = x0 + (i + .5) * (x1 - x0) / n + R.uniform(-.02, .02)
            s.quad((x, y - .05 - R.uniform(0, .03), z), .31, .31, pr, face, f'sleeve{R.randrange(16)}', 'sleeves', turn=R.uniform(-.03, .03), tilt=-.12)
shelf(.15, 4.0, 4.1, .55, 6); shelf(4.4, 6.5, 4.1, .55, 6)
for x in (.12, 2.05, 4.0, 4.38, 6.52): s.box((x, 4.08, 1.6), (.05, .26, 2.9), wood, .008, 'shelves')
# rows of spines at the left and right wall
for z in range(5):
    y = .5
    while y < 3.9:
        w = R.uniform(.012, .04); h = R.uniform(.28, .32)
        s.box((.12, y, .55 + z * .46 + h / 2 - .16), (.24, w, h), mat('plain', R.choice(['#c23a5a', '#2a6a9a', '#d8c8a8', '#5a2a8a', '#e0a040', '#2a8a6a', '#e8e0d8', '#302840']), 1.0), 0, 'spines', skip='kb'); y += w + .004
    s.box((.13, 2.2, .37 + z * .46), (.28, 3.5, .03), wood, .004, 'shelves')
# crates full of records behind the window, counter with a turntable, flowers of cables
for i, x in enumerate((.55, 1.15, 1.75, 2.45)):
    h = .84
    s.box((x, .28, h + .11), (.52, .42, .24), wood if i % 2 else mat('plain', '#2a5a8a', 1.0), .012, 'crates')
    for k in range(9):
        a = -.25 - k * .02
        s.quad((x + R.uniform(-.02, .02), .12 + k * .042, h + .27), .31, .31, pr, '-y', f'sleeve{R.randrange(16)}', 'sleeves', tilt=a)
s.box((3.3, .5, .9), (1.0, .55, .1), wood2, .015, 'counter'); s.box((3.3, .55, .5), (.94, .45, .75), wood2, .015, 'counter')
s.box((3.3, .45, 1.0), (.5, .38, .09), mat('plain', '#26242e', .5), .02, 'deck'); s.cyl((3.27, .45, 1.045), (3.27, .45, 1.062), .155, steel, 28, 'deck'); s.mark('platter', 3.27, .45, 1.068)
s.pipe([(3.5, .58, 1.05), (3.5, .58, 1.1), (3.45, .4, 1.1), (3.36, .36, 1.085)], .008, steel, 'deck')
# the record that hangs in the window, turning
s.mark('disc', 1.98, -.16, 1.95); s.wire((1.98, -.12, 3.0), (1.98, -.12, 2.3), 0, black, .004, 3, 'disc_wire')
# door
s.box((4.32, -.1, 1.48), (.1, .12, 2.68), fr, .012, 'door'); s.box((6.5, -.1, 1.48), (.1, .12, 2.68), fr, .012, 'door'); s.box((5.4, -.1, 2.6), (2.2, .12, .1), fr, .012, 'door')
with s.at(4.42, -.12, 0, turn=-1.25):
    for x in (.05, .95): s.box((x, 0, 1.36), (.09, .05, 2.4), fr, .01, 'door')
    for z in (.2, 1.05, 2.52): s.box((.5, 0, z), (.9, .05, .1 if z != .2 else .22), fr, .01, 'door')
    s.quad((.5, 0, 1.78), .82, 1.4, glass, obj='glass'); s.quad((.5, -.03, 1.95), .4, .13, mat('plain', '#ffffff', .6, 1, 2.2, 0, F_PRINT), pic='open', obj='door'); s.cyl((.86, -.06, .95), (.86, -.06, 1.35), .012, steel, 8, 'door')
s.box((5.42, -.36, .2), (2.1, .5, .12), mat('concrete', '#8a8790'), .02, 'step')
# things in front of it
with s.at(4.15, -.82, .125, turn=.12):
    for i in range(2):
        s.box((0, 0, .16 + i * .32), (.52, .38, .3), mat('plain', ['#a8281e', '#c8a028'][i], 1.0), .02, 'beer')
        for k in range(3): s.box((-.17 + k * .17, -.195, .2 + i * .32), (.12, .02, .1), black, 0, 'beer')
    s.mark('cat', 0, 0, .635)
with s.at(6.1, -.75, .125):
    s.lathe([(0, .17), (.02, .18), (.46, .22), (.5, .235), (.5, .2)], (0, 0, 0), (0, 0, 1), mat('metal', '#a8a8b8', .7), 18, 'umbrellas')
    for i, q in enumerate(('#d02070', '#2060c0', '#e8e8f0', '#1a1a24')):
        a = i * 1.7; s.tube([(math.cos(a) * .07, math.sin(a) * .07, .1), (math.cos(a) * .17, math.sin(a) * .17, .82)], .03, mat('leather', q), 7, 'umbrellas', r2=.012); s.tube([(math.cos(a) * .17, math.sin(a) * .17, .82), (math.cos(a) * .19, math.sin(a) * .19, .95)], .012, black, 6, 'umbrellas')
s.quad((4.05, -.17, 1.75), .3, .45, pr, pic='poster_fm', obj='posters'); s.quad((6.8, -.17, 1.9), .32, .48, pr, pic='poster_cat', obj='posters'); s.quad((6.8, -.17, 1.35), .3, .22, pr, pic='stickers', obj='posters')

# ---------------------------------------------------------------- shuttered house, x 7.0 .. 13, machines in front
br = mat('brick', '#7a5a62')
s.box((10.6, .3, 4.6), (7.2, .6, 9.2), br, 0, 'house_r', skip='kb'); s.box((8.9, -.05, 1.5), (2.9, .1, 2.75), mat('shutter', '#6a7080'), 0, 'shutter'); s.quad((8.9, -.105, 1.55), 2.5, 1.26, pr, pic='shutter_art', obj='shutter')
s.box((8.9, -.12, 2.98), (3.1, .34, .32), frame, .02, 'shutter')
for i, (x, p, gl) in enumerate(((7.62, 'machine_cyan', '#c8f4ff'), (8.72, 'machine_red', '#ffe4d8'))):
    s.box((x, -.62, 1.06), (1.0, .72, 1.86), mat('plain', ['#1a4a72', '#8a1c2c'][i], .5), .03, 'machines'); x0, y0, x1, y1 = PRINT[p]
    cut = y0 + (y1 - y0) * (1 - 352 / 508)
    s.quad((x, -.984, 1.31), .94, 1.29, mat('plain', '#ffffff', .4, 3, 3.6, 0, F_PRINT), pic=(x0, cut, x1, y1), obj='machine_front'); s.quad((x, -.984, .385), .94, .54, mat('plain', '#ffffff', .6, flags=F_PRINT), pic=(x0, y0, x1, cut), obj='machine_front')
    s.box((x, -.62, .1), (.94, .66, .1), black, 0, 'machines')
s.mark('machine', 8.15, -1.0, 1.35)
s.box((9.62, -.55, .5), (.4, .4, .75), mat('plain', '#4a78a0', .9), .03, 'bin'); s.cyl((9.62, -.55, .87), (9.62, -.55, .9), .1, black, 14, 'bin')
# outside stairs
for i in range(12): s.box((10.7 + i * .26, -.55, .27 + i * .24), (.3, .9, .05), mat('rust', '#8a6a60'), .008, 'stairs')
for y in (-.12, -.98): s.tube([(10.55, y, .15), (13.75, y, 3.1)], .035, mat('rust', '#7a5a54'), 6, 'stairs'); s.tube([(10.55, y, 1.05), (13.75, y, 4.0)], .02, mat('rust', '#7a5a54'), 6, 'stairs')
for i in range(6): s.cyl((10.7 + i * .55, -.98, .27 + i * .51), (10.7 + i * .55, -.98, 1.2 + i * .51), .014, mat('rust', '#7a5a54'), 6, 'stairs')

# ---------------------------------------------------------------- alley, x -3.0 .. -0.4
s.box((-.36, 8.5, 5), (.08, 17, 10), mat('peeling', '#6a6078'), 0, 'alley_r', skip='kbt'); s.box((-3.04, 8.5, 5), (.08, 17, 10), br, 0, 'alley_l', skip='kbt'); s.quad((-1.7, 17, 5), 2.7, 10, dark, obj='alley_end')
for y, z, p, side, g in ((2.6, 3.9, 'tall_bath', 1, 5), (6.2, 4.6, 'tall_mahjong', -1, 5), (10.4, 4.0, 'tall_hotel', 1, 5)):
    x = -.95 if side > 0 else -2.45
    s.box((x, y, z), (.66, .16, 2.5), black, .015, 'alley_signs'); s.quad((x, y - .085, z), .58, 2.4, mat('plain', '#ffffff', .5, g, 3.4, 10 + int(y) % 3, F_PRINT), pic=p, obj='alley_signs')
    for dz in (-.8, .8): s.box(((x + (-.4 if side > 0 else -3.0)) / 2 + (.1 if side > 0 else -.1), y, z + dz), (.42, .04, .04), frame, 0, 'alley_signs')
t = [(math.cos(a) * .85 - 1.7, 16.8, 3.1 + math.sin(a) * .85) for a in np.linspace(0, math.tau, 40, endpoint=False)]
s.tube(t, .035, mat('plain', '#ff3a9a', group=5, power=14, flags=F_TUBE), 8, 'ring', closed=True); s.quad((-1.7, 16.86, 3.1), 1.0, .5, mat('plain', '#ffffff', .5, 5, 2.4, 0, F_PRINT), pic='station', obj='ring')
for i in range(5):
    y = 1.6 + i * 3; z = 2.3 + (i % 2) * .5
    s.ball((-2.72 if i % 2 else -.62, y, z), .13, mat('leather', '#ff7a4a', 1, 4, 4, 8 + i % 2), 12, 'lanterns', 1.2)
for y in (1.2, 4.4, 8.0): s.box((-2.78, y, 5.6 - y * .2), (.44, .8, .56), mat('metal', '#a0a4b0'), .02, 'ac')
s.pipe([(-.46, .5, 0), (-.46, .5, 6.4), (-.46, 3, 6.6), (-.46, 3, 9)], .045, mat('rust', '#6a5a5a'), clips=frame); s.pipe([(-2.94, .9, 9), (-2.94, .9, 3.2), (-2.94, 5, 3.0), (-2.94, 5, 0)], .055, steel, clips=frame); s.pipe([(-.46, .72, 0), (-.46, .72, 9)], .03, frame)
for i, (x, y) in enumerate(((-2.6, 2.2), (-2.55, 2.75), (-.75, 5.2))): s.ball((x, y, .26), .3, mat('plain', '#15151c', .5), 12, 'bags', .8)
s.box((-.8, 1.7, .42), (.5, .7, .8), mat('metal', '#2a5a50'), .03, 'bags'); s.box((-.8, 1.7, .85), (.56, .76, .06), mat('metal', '#234a44'), .02, 'bags')
s.mark('alley', -1.7, 8, 2.5)

# ---------------------------------------------------------------- ramen, x -10.5 .. -3.0
w2 = mat('wood', '#5a3a2c')
s.box((-3.25, .1, 1.7), (.5, .5, 3.4), w2, .015, 'ramen'); s.box((-8.4, .1, 1.7), (.4, .5, 3.4), w2, .015, 'ramen'); s.box((-5.85, .1, 3.05), (5.4, .5, .75), w2, .015, 'ramen')
s.box((-5.85, -.3, 3.5), (5.9, 1.3, .1), mat('shutter', '#5a4a58'), .02, 'ramen_roof'); s.box((-5.85, -.93, 3.42), (5.94, .06, .2), wood2, .01, 'ramen_roof')
s.box((-5.85, .02, .62), (4.7, .5, 1.0), wood, .02, 'ramen'); s.box((-5.85, -.12, 1.15), (4.9, .72, .07), mat('wood', '#a06a3c', .6), .015, 'ramen')
s.quad((-5.85, 2.9, 1.7), 5.2, 3.4, mat('plaster', '#c08a5a'), obj='ramen_in'); s.quad((-8.2, 1.5, 1.7), 3, 3.4, mat('plaster', '#c08a5a'), '+x', obj='ramen_in'); s.quad((-3.5, 1.5, 1.7), 3, 3.4, mat('plaster', '#c08a5a'), '-x', obj='ramen_in'); s.quad((-5.85, 1.5, 3.3), 5.2, 3, wood2, '-z', obj='ramen_in'); s.quad((-5.85, 1.5, .1), 5.2, 3, dark, '+z', obj='ramen_in')
for z in (1.75, 2.2):
    s.box((-5.3, 2.75, z), (3.4, .28, .04), wood2, .006, 'ramen_in')
    x = -6.9
    while x < -3.8:
        q = R.random()
        if q < .5: s.lathe([(0, .05), (.02, .05), (.11, .115), (.12, .118), (.11, .1), (.05, .04)], (x, 2.72, z + .02), (0, 0, 1), mat('plain', R.choice(['#c8283a', '#f0e8dc', '#28405a']), .4), 14, 'bowls')
        else: s.lathe([(0, .04), (.2, .045), (.25, .016), (.32, .016)], (x, 2.72, z + .02), (0, 0, 1), mat('plain', R.choice(['#2a5a3a', '#7a3a1a', '#e8dcc0', '#3a2a5a']), .3), 10, 'bowls')
        x += R.uniform(.16, .27)
s.quad((-7.6, 2.86, 2.0), .9, .9, mat('plain', '#ffffff', .7, flags=F_PRINT), pic='menu', obj='ramen_in'); s.quad((-4.0, 2.86, 2.75), .3, .44, pr, pic='poster_ramen', obj='ramen_in')
for x in (-7.2, -5.85, -4.5): s.wire((x, .9, 3.3), (x, .9, 2.55), 0, black, .006, 2, 'ramen_in'); s.lathe([(0, .03), (.04, .05), (.16, .2), (.17, .2)], (x, .9, 2.6), (0, 0, -1), mat('metal', '#5a1a14', .5), 18, 'ramen_in', caps=False); s.ball((x, .9, 2.44), .06, mat('plain', '#ffd9a0', group=4, power=60), 10, 'ramen_in')
for x, r_, h in ((-7.0, .24, .42), (-6.3, .2, .36), (-4.4, .26, .3)): s.lathe([(0, r_), (h, r_), (h, r_ * .9), (h - .04, r_ * .9)], (x, 1.3, 1.0), (0, 0, 1), steel, 20, 'pots'); s.mark('pot', x, 1.3, 1.0 + h)
s.box((-5.85, 1.35, .55), (4.4, .7, .9), steel, .02, 'pots')
# cloth, lanterns, stools
for k in range(4):
    x0 = -7.95 + k * 1.05; u0, v0, u1, v1 = PRINT['noren']; du = (u1 - u0) / 4
    pts, fc, uv = [], [], []
    for i in range(9):
        for j in range(4): pts.append((x0 + i / 8 * 1.0, -.22 - .05 * j / 3 * math.sin(i * 1.3 + k), 2.66 - j / 3 * .72))
    for i in range(8):
        for j in range(3):
            fc.append((i * 4 + j, i * 4 + j + 1, (i + 1) * 4 + j + 1, (i + 1) * 4 + j)); uv.append([(u0 + du * (k + a / 8), v1 + (v0 - v1) * b / 3) for a, b in ((i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j))])
    s.add('noren', pts, fc, mat('plain', '#ffffff', 1.0, flags=F_PRINT | F_SOFT), uvs=uv)
s.cyl((-8.1, -.2, 2.68), (-3.6, -.2, 2.68), .018, wood, 8, 'noren')
for i, x in enumerate((-8.35, -3.55, -2.95)):
    red = mat('leather', '#ff3a20', 1.0, 4, 7, 8 + i % 2)
    s.lathe([(-.31, .1), (-.27, .17), (-.14, .225), (0, .24), (.14, .225), (.27, .17), (.31, .1)], (x, -1.05, 2.72), (0, 0, 1), red, 20, 'big_lanterns'); [s.lathe([(-.008, .1 + .143 * math.sqrt(max(0, 1 - (h / .33) ** 2))), (.008, .103 + .143 * math.sqrt(max(0, 1 - (h / .33) ** 2)))], (x, -1.05, 2.72 + h), (0, 0, 1), mat('leather', '#7a1208', 1.0, 4, 1.4, 8 + i % 2), 20, 'big_lanterns', caps=False) for h in np.linspace(-.26, .26, 9)]; s.cyl((x, -1.05, 3.03), (x, -1.05, 3.09), .11, black, 16, 'big_lanterns'); s.cyl((x, -1.05, 2.36), (x, -1.05, 2.42), .11, black, 16, 'big_lanterns'); s.mark('lantern', x, -1.05, 2.72)
for x in (-7.5, -6.5, -5.4, -4.4): s.cyl((x, -.85, .125), (x, -.85, .16), .17, steel, 16, 'stools'); s.cyl((x, -.85, .16), (x, -.85, .72), .03, steel, 10, 'stools'); s.lathe([(0, .16), (.02, .18), (.08, .18), (.1, .15)], (x, -.85, .72), (0, 0, 1), mat('leather', '#b02030', .6), 20, 'stools')
s.mark('stool', -5.4, -.85, .82)
with s.at(-9.0, -.95, .125, turn=.25):  # standing board
    for t_ in (-1, 1): s.quad((0, t_ * .12, .45), .55, .9, mat('plain', '#ffffff', .8, flags=F_PRINT), '-y' if t_ < 0 else '+y', 'poster_ramen', 'board', tilt=-.13 if t_ < 0 else -.13)

# ---------------------------------------------------------------- upper floors
s.box((-6.75, .35, 6.4), (7.5, .5, 5.9), mat('plaster', '#5a5268'), 0, 'upper_l', skip='kb'); s.box((3.3, .55, 7.6), (7.4, .5, 4.0), mat('brick', '#5a4654'), 0, 'upper_m', skip='kb')
def win(x, y, z, w, h, kind, aux=0, balcony=False):
    s.box((x, y, z), (w + .16, .12, h + .16), frame, .015, 'windows')
    if kind == 'dark': s.quad((x, y - .065, z), w, h, mat('plain', '#20283c', .12), obj='windows')
    else: s.quad((x, y - .065, z), w, h, mat('plain', '#ffffff', .6, 2 if kind == 'window_a' else 5, 1.3, aux, F_PRINT), pic=kind, obj='windows')
    s.box((x, y - .08, z), (.04, .04, h), frame, 0, 'windows'); s.box((x, y - .07, z - h / 2 - .1), (w + .24, .16, .05), mat('concrete', '#77727c'), .01, 'windows')
    if balcony:
        for k in range(int(w / .12) + 3): s.cyl((x - w / 2 - .15 + k * .12, y - .5, z - h / 2 - .1), (x - w / 2 - .15 + k * .12, y - .5, z - h / 2 + .6), .009, frame, 5, 'balcony')
        s.box((x, y - .3, z - h / 2 - .14), (w + .45, .5, .07), mat('concrete', '#77727c'), .01, 'balcony'); s.box((x, y - .5, z - h / 2 + .62), (w + .45, .04, .04), frame, 0, 'balcony')
win(-9.3, .06, 5.0, 1.1, 1.4, 'window_a', 13); win(-7.5, .06, 5.0, 1.1, 1.4, 'dark'); win(-5.0, .06, 5.0, 1.5, 1.5, 'window_b', 14, True); win(-9.0, .06, 7.7, 1.4, 1.4, 'dark'); win(-6.2, .06, 7.7, 1.2, 1.4, 'window_a', 15); win(-4.2, .06, 7.8, .9, 1.3, 'dark')
win(1.2, .26, 7.3, 1.5, 1.5, 'dark', 0, True); win(4.0, .26, 7.3, 1.2, 1.5, 'window_b', 13); win(6.0, .26, 7.3, .9, 1.5, 'window_a', 14)
win(8.5, -.04, 5.0, 1.3, 1.5, 'window_a', 15, True); win(11.2, -.04, 5.2, 1.2, 1.4, 'dark'); win(9.0, -.04, 7.6, 1.2, 1.4, 'dark')
def ac(x, y, z):
    s.box((x, y - .18, z), (.82, .32, .56), mat('metal', '#a8aab8', .9), .025, 'ac'); s.cyl((x - .12, y - .345, z), (x - .12, y - .35, z), .22, black, 22, 'ac')
    for k in range(5): s.cyl((x - .12 + .0, y - .36, z), (x - .12 + math.cos(k * 1.257) * .2, y - .36, z + math.sin(k * 1.257) * .2), .008, steel, 4, 'ac')
    s.lathe([(0, .235), (.012, .235), (.012, .215)], (x - .12, y - .345, z), (0, -1, 0), frame, 22, 'ac', caps=False)
    for dx in (-.3, .3): s.box((x + dx, y - .15, z - .32), (.04, .3, .05), frame, 0, 'ac')
    s.pipe([(x + .3, y - .05, z - .1), (x + .52, y - .05, z - .1), (x + .52, y - .05, z - 1.4)], .022, cream, 'ac')
ac(-7.5, .1, 6.35); ac(-3.8, .1, 6.3); ac(2.6, .3, 6.3); ac(5.0, .3, 6.2); ac(10.0, 0, 4.1); ac(11.9, 0, 6.6)
# signs that stick out over the street: ramen, karaoke, hotel; round one for the café
for x, y, z, p, g, a in ((-3.05, -.75, 5.7, 'tall_ramen', 4, 10), (7.25, -.8, 6.5, 'tall_karaoke', 5, 11), (-10.3, -.8, 5.6, 'tall_denki', 3, 12)):
    s.box((x, y, z), (.2, .82, 3.1), black, .02, 'tall_signs')
    for sx, f_ in ((-1, '-x'), (1, '+x')): s.quad((x + sx * .106, y, z), .72, 2.96, mat('plain', '#ffffff', .5, g, 3.2, a, F_PRINT), f_, p, 'tall_signs')
    for dz in (-1.2, 1.2): s.box((x, y + .6, z + dz), (.05, .5, .05), frame, 0, 'tall_signs')
s.quad((-6.9, -1.0, 3.98), 3.4, .84, mat('plain', '#ffffff', .5, 5, 2.6, 0, F_PRINT), pic='sign_hotel', obj='hotel_sign'); s.box((-6.9, -.93, 3.98), (3.5, .12, .94), black, .015, 'hotel_sign')
arrow = [(-4.75, -1.0, 3.62), (-4.75, -1.0, 4.34), (-4.75, -1.0, 4.34)]
s.tube([(-4.95, -1.0, 4.3), (-4.45, -1.0, 4.3), (-4.45, -1.0, 3.72), (-4.62, -1.0, 3.9), (-4.45, -1.0, 3.72), (-4.28, -1.0, 3.9)], .02, mat('plain', '#ffd24a', group=5, power=12, flags=F_TUBE), 7, 'hotel_sign')
# laundry
s.wire((-6.0, -.45, 6.05), (-4.0, -.45, 6.05), .05, black, .006); 
for i, (x, w, h, q) in enumerate(((-5.7, .34, .5, '#c8d0e0'), (-5.2, .4, .36, '#d06a8a'), (-4.75, .26, .56, '#5a7aa0'), (-4.35, .3, .3, '#e0d8c0'))): s.quad((x, -.45, 6.0 - h / 2), w, h, mat('leather', q, 1.3, flags=F_SOFT), obj='laundry', turn=R.uniform(-.06, .06))
s.box((-6.75, .1, 9.4), (7.6, .9, .2), mat('concrete', '#6a6672'), .02, 'roofline'); s.box((3.3, .3, 9.65), (7.5, .9, .2), mat('concrete', '#6a6672'), .02, 'roofline')

# ---------------------------------------------------------------- poles and wires
pole = mat('concrete', '#6c6872')
for px, py in ((-3.45, -2.25), (10.4, -2.25)):
    s.tube([(px, py, 0), (px, py, 10)], .16, pole, 16, 'poles', r2=.11)
    for z, l in ((7.9, 2.0), (8.7, 1.6)): s.box((px, py, z), (.09, l, .09), frame, .01, 'poles')
    for z, l in ((7.9, 2.0), (8.7, 1.6)):
        for k in (-1, 0, 1): s.lathe([(0, .03), (.03, .05), (.06, .03), (.09, .045), (.12, .02)], (px, py + k * l * .42, z + .045), (0, 0, 1), cream, 10, 'poles')
    s.lathe([(0, .2), (.02, .24), (.62, .24), (.66, .16), (.7, .16)], (px + .38, py - .02, 6.6), (0, 0, 1), mat('metal', '#6a6e7a'), 18, 'poles'); s.box((px + .16, py, 6.9), (.3, .1, .1), frame, 0, 'poles')
    for k in range(8): s.box((px + (.17 if k % 2 else -.17), py, 2.4 + k * .42), (.18, .02, .02), steel, 0, 'poles')
    s.box((px, py - .17, 1.62), (.3, .05, .62), mat('metal', '#8a8c96'), .01, 'poles'); s.quad((px, py - .2, 1.7), .24, .4, pr, pic='keep' if px < 0 else 'stickers', obj='poles')
    # lamp
    s.pipe([(px, py, 5.5), (px, py - .7, 5.9), (px, py - 1.5, 5.92)], .035, frame, 'street_lamp'); s.box((px, py - 1.62, 5.88), (.2, .6, .09), frame, .02, 'street_lamp'); s.quad((px, py - 1.62, 5.83), .16, .5, mat('plain', '#dfe6ff', group=6, power=60), '-z', obj='street_lamp'); s.mark('streetlamp', px, py - 1.62, 5.8)
A, B = (-3.45, -2.25), (10.4, -2.25)
for z, l in ((8.0, 2.0), (8.8, 1.6)):
    for k in (-1, 0, 1):
        y = A[1] + k * l * .42
        s.wire((A[0], y, z), (B[0], y, z), .55 + .1 * k, black, .013, 22); s.wire((A[0], y, z), (-17, y - .2, z + .2), .5, black, .013, 12); s.wire((B[0], y, z), (24, y, z + .1), .4, black, .013, 10)
# The cable that feeds the shop: the current comes along here.
feed = np.concatenate([s.wire((-17, -2.45, 7.2), (-3.45, -2.3, 7.35), .5, black, .02, 24, 'feed'), s.wire((-3.45, -2.3, 7.35), (.7, -.3, 5.6), .45, black, .018, 18, 'feed')])
for p in feed: s.mark('feed', *p)
for a, b, g in (((-3.45, -2.25, 7.0), (-8.0, .1, 6.9), .3), ((-3.45, -2.25, 7.1), (-2.98, .2, 6.4), .1), ((-3.45, -2.25, 6.8), (3.4, .1, 6.6), .5), ((10.4, -2.25, 7.0), (7.2, .1, 6.4), .25), ((10.4, -2.25, 7.1), (12.5, 0, 6.6), .2), ((-3.45, -2.25, 6.9), (7.0, .3, 9.0), .4), ((-10.4, .1, 7.0), (-3.45, -2.25, 7.6), .4)): s.wire(a, b, g, black, .011, 14)
for k in range(5): s.pipe([(-3.45 + .1 * math.cos(k * 1.3), -2.25 + .14 * math.sin(k * 1.3) - .05, 6.4 - k * .13), (-3.45 + .4 * math.cos(k * 1.1), -2.4 - .25 * math.sin(k + 1), 6.0 - k * .17), (-3.45 + .1 * math.cos(k * 2), -2.38, 5.4 - k * .2)], .011, black, 'coil')
s.mark('crow', 7.25, -.8, 8.08)

# ---------------------------------------------------------------- the end of the street on both sides, far houses
for x, y, w, h, q in ((-13.6, 1.2, 5.6, 12, '#3c3850'), (-19, -1.5, 5, 15, '#343048'), (16.8, .8, 5.6, 13, '#3c3450'), (21.5, -1.0, 5, 10, '#302c44')):
    s.box((x, y + 1, h / 2), (w, 2, h), mat('plaster', q), 0, 'far', skip='kb')
    for i in range(int(w / 1.3)):
        for j in range(int(h / 2.1)):
            if R.random() < .5: s.quad((x - w / 2 + .8 + i * 1.3, y - .02, 1.9 + j * 2.1), .7, 1.0, mat('plain', '#ffffff', .6, 5 if R.random() < .5 else 2, .8, 0, F_PRINT) if R.random() < .55 else mat('plain', '#1c2236', .1), pic=R.choice(['window_a', 'window_b']), obj='far')
s.box((-14.2, .6, 3.4), (3.0, .14, .8), black, .02, 'far'); s.quad((-14.2, .52, 3.4), 2.9, .7, mat('plain', '#ffffff', .5, 5, 2.8, 0, F_PRINT), pic='sign_game', obj='far')
s.box((16.6, .2, 3.6), (3.4, .14, .9), black, .02, 'far'); s.quad((16.6, .12, 3.6), 3.3, .8, mat('plain', '#ffffff', .5, 4, 2.4, 0, F_PRINT), pic='sign_cafe', obj='far')
# Houses across the road, never seen themselves: objects that begin with x_ only give light.
for x, z, w, h, q, g, pw in ((-9, 4.6, 5, 1.6, '#8a3cff', 5, 2.2), (-1, 6.0, 4.5, 2.0, '#22b8ff', 1, 2.4), (8, 4.2, 5, 1.4, '#ff3aa8', 0, 1.8), (3, 2.0, 6, 1.6, '#ffd9b8', 2, .7)):
    s.quad((x, -17, z), w, h, mat('plain', q, 1, g, pw), '+y', obj='x_across')
# Roofs across the road that stand between the street and the morning sun. A gap lets one beam through to the sign.
dark = mat('concrete', '#6a6672')
for x0, x1, h in ((-40, -31, 10.5), (-31, -24, 12.5), (-24, -18.5, 9.6), (-18.5, -12.6, 11.4), (-9.6, -4.5, 10.4), (-4.5, 1.5, 12.0), (1.5, 8, 9.8), (8, 16, 11.6), (16, 30, 10.4)):
    s.box(((x0 + x1) / 2, -18.5, h / 2), (x1 - x0, 3, h), dark, 0, 'x_sun_roofs')
    s.cyl((x0 + 1.4, -18, h), (x0 + 1.4, -18, h + 1.5), .75, dark, 14, 'x_sun_roofs')
    for k in range(3): s.box((x0 + 2.8 + k * .5, -17.4, h + .7 + .2 * k), (.05, .05, 1.4 + .4 * k), dark, 0, 'x_sun_roofs')
    s.box((x0 + 3.3, -17.4, h + 1.35), (1.3, .05, .05), dark, 0, 'x_sun_roofs'); s.box(((x0 + x1) / 2, -17.1, h + .45), (x1 - x0, .05, .05), dark, 0, 'x_sun_roofs')
    for k in range(int((x1 - x0) / .9)): s.box((x0 + .45 + k * .9, -17.1, h + .22), (.05, .05, .45), dark, 0, 'x_sun_roofs')
def sun(x, y, high): k = math.cos(math.radians(high)) / math.hypot(x, y); return [x * k, y * k, math.sin(math.radians(high))]
s.marks['suns'] = [sun(-.66, -.75, 8.5), sun(-.64, -.77, 14.5), sun(-.62, -.785, 21)]
for e in ((-7, -10.5, 1.7), (7, -10.5, 1.7), (0, -11.5, 4.5), (-1.7, -3, 1.4), (5, -5, 1.2), (-6, -4, 1.5), (0, -9, .5), (3, -3.5, 1.7), (11, -8, 2)): s.mark('eye', *e)
s.marks['probe_box'] = [[-9.5, -5.5, .5, 9.5, -.6, 2.3, 11, 4, 2]]
s.finish()
