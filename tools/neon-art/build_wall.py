"""The yard behind the workshop where the signs of the quarter are bent: a long dark wall with steel mesh. The glass animals hang themselves up."""
import sys
import os; sys.path.insert(0, os.environ['NEON_TOOLS'])
import importlib, kit; importlib.reload(kit)
from kit import *
DELA = os.environ['NEON_TOOLS'] + '/../../assets/fonts/DelaGothicOne.ttf'
# Lamps: 0 windows of the workshop, 1 lamp over the door, 2 big letters, 3 small red ones, 5 houses behind, 6 lamps on the wall, 7 sky
s = Set('wall', 23); R = s.rng
tiles, dado, conc, dark = mat('tiles', '#2c3148', 1.1), mat('tiles', '#1f2236', .9), mat('concrete', '#55566a', .9), mat('plain', '#0d0d14', .7)
steel, rust, galv, wood = mat('metal', '#3a3d4a', .8), mat('rust', '#6a5a58', 1), mat('metal', '#7c8494', .7), mat('wood', '#5c4434')
road = mat('asphalt', '#50505e', .5, flags=F_WET); plinth = mat('concrete', '#6a6a7c', .8)
L, H = 19.0, 6.2
BAY = 3.8
n = int(2 * L / BAY)
for i in range(n):
    x = -L + BAY * (i + .5)
    for z0, z1, m in ((0, 1.15, dado), (1.15, 3.6, tiles), (3.6, H, tiles)): s.quad((x, 0, (z0 + z1) / 2), BAY, z1 - z0, m, obj='wall')
    s.box((x, -.03, 1.15), (BAY, .06, .07), conc, .012, 'trim')
    # Pillar between two fields
    px = x - BAY / 2
    s.box((px, -.10, H / 2), (.34, .24, H), conc, .03, 'pillars'); s.box((px, -.13, .32), (.44, .34, .64), conc, .04, 'pillars')
    # Steel mesh, a hand in front of the wall
    w, z0, z1, y = BAY - .52, .62, 4.9, -.17
    if i in (1, 2): w = 0
    for sx in (-1, 1) if w else (): s.box((x + sx * w / 2, y, (z0 + z1) / 2), (.045, .045, z1 - z0), steel, 0, 'mesh')
    for z in (z0, z1) if w else (): s.box((x, y, z), (w, .045, .045), steel, 0, 'mesh')
    k = int(w / .27)
    for q in range(1, k): s.box((x - w / 2 + q * w / k, y, (z0 + z1) / 2), (.011, .011, z1 - z0), dark, 0, 'mesh', skip='tbk')
    k = int((z1 - z0) / .27) if w else 1
    for q in range(1, k): s.box((x, y - .011, z0 + q * (z1 - z0) / k), (w, .011, .011), dark, 0, 'mesh', skip='lrk')
    for sx in (-1, 1) if w else ():
        for z in (z0 + .3, z1 - .3): s.cyl((x + sx * w / 2, 0, z), (x + sx * w / 2, y, z), .02, galv, 6, 'mesh')
    # Plinth on which the plants stand
    s.box((x, -.24, .11), (BAY - .36, .30, .22), plinth, .025, 'plinth')
    # Transformers with cables that feed the glass
    if i % 2 == 0:
        tx = x + R.uniform(-1.2, 1.2); tz = 5.35
        s.box((tx, -.12, tz), (.52, .20, .34), galv, .02, 'boxes'); [s.box((tx - .20 + j * .08, -.23, tz), (.03, .03, .28), steel, 0, 'boxes') for j in range(6)]
        s.quad((tx + .14, -.249, tz + .06), .16, .12, mat('plain', '#ffffff', .5, flags=F_PRINT), pic='keep', obj='prints')
        for j in (-1, 1):
            s.cyl((tx + j * .2, -.12, tz - .17), (tx + j * .2, -.12, tz - .27), .03, mat('plain', '#c8c0b4', .3), 8, 'boxes')
            s.wire((tx + j * .2, -.12, tz - .27), (tx + j * R.uniform(.7, 1.5), -.19, R.uniform(3.6, 4.6)), .22, dark, .009)
    else:
        with s.at(x + R.uniform(-.9, .9), 0, 5.4):
            s.box((0, -.24, 0), (.86, .44, .62), mat('metal', '#8a8a96', .9), .03, 'aircon'); s.lathe([(0, .25), (.02, .26), (.03, .24)], (-.12, -.47, 0), (0, -1, 0), dark, 18, 'aircon')
            for q in np.linspace(-.2, .2, 7): s.box((-.12, -.49, q), (2 * math.sqrt(.0625 - q * q * .98), .012, .012), galv, 0, 'aircon')
            s.pipe([(.3, -.1, -.3), (.3, -.1, -.62), (.95, -.1, -.62), (.95, -.02, -.62)], .022, mat('leather', '#a8a49c', 1), seg=6)
# Long lines: conduits, a gutter, the edge of the roof
s.box((0, -.06, H + .12), (2 * L, .5, .24), conc, .03, 'edge'); s.box((0, -.30, H + .02), (2 * L, .16, .14), galv, .03, 'edge')
for z, r in ((5.72, .03), (5.82, .018), (5.02, .022)): s.tube([(-L, -.06, z), (L, -.06, z)], r, steel, 6, 'pipes')
for x in (-14.4, -3.2, 6.1, 13.3): s.pipe([(x, -.22, H), (x, -.22, 5.9), (x, -.09, 5.6), (x, -.09, .5), (x, -.32, .16)], .05, rust, clips=steel, seg=8)
for a, b, c in ((-17, -9, .4), (-10, 1, .6), (-1, 8, .5), (5, 16, .7)): s.wire((a, -.3, 5.9), (b, -.3, 5.8), c * .5, dark, .013, 18)
# The lamps on the wall that show the way
for i in range(1, n, 2):
    x = -L + BAY * i
    s.cyl((x, -.22, 4.35), (x, -.5, 4.45), .018, steel, 7, 'lamps'); s.lathe([(0, .03), (.03, .06), (.10, .17), (.115, .17)], (x, -.52, 4.52), (0, -.12, -1), steel, 16, 'lamps', caps=False); s.ball((x, -.53, 4.42), .055, mat('plain', '#ffb070', .4, 6, 9, 8 + i // 2), 10, 'lamps')
# The workshop at the left: a wide window, a door, glass inside
wx = -13.4
s.box((wx, -.06, 1.72), (4.3, .22, 2.0), steel, .02, 'shop'); s.quad((wx, .85, 1.75), 4.2, 2.0, mat('plaster', '#c89868', 1), obj='shop')
s.quad((wx, -.19, 1.72), 4.04, 1.76, mat('plain', '#ffb468', .5, 0, 2.4, 1), obj='pane')
for q in np.linspace(-1.35, 1.35, 3): s.box((wx + q, -.20, 1.72), (.05, .05, 1.8), steel, 0, 'shop')
s.box((wx, -.20, 1.25), (4.1, .05, .05), steel, 0, 'shop')
for q, (c, k) in enumerate((('#1a0f14', 'a'), ('#22141a', 'b'), ('#1a0f14', 'c'), ('#22141a', 'd'), ('#180e12', 'e'), ('#22141a', 'f'))):
    x = wx - 1.7 + q * .68; z = 1.95 + (q * 53 % 7) * .04
    pts = {'a': [(0, .0), (.1, .2), (.0, .4), (-.12, .2), (0, 0)], 'b': [(-.16, 0), (.16, 0), (0, .3), (-.16, 0)], 'c': [(math.cos(t) * .17, .17 + math.sin(t) * .17) for t in np.linspace(0, math.tau, 16)], 'd': [(0, 0), (0, .36), (.12, .22), (0, .22)], 'e': [(-.14, .3), (.14, .3), (-.12, 0), (.14, 0)], 'f': [(math.cos(t) * (.08 + t * .02), .16 + math.sin(t) * (.08 + t * .02)) for t in np.linspace(0, 9, 24)]}[k]
    s.tube([(x + a, -.215, z + b) for a, b in pts], .013, mat('plain', c, .3), 6, 'glasswork'); s.wire((x, -.215, 2.6), (x, -.215, z + .34), 0, dark, .004, 3)
s.box((wx, -.215, 1.02), (3.9, .02, .22), mat('plain', '#160d10', 1), 0, 'glasswork')
for q in range(9): s.lathe([(0, .02), (.12 + .1 * (q % 3), .02)], (wx - 1.75 + q * .43, -.225, 1.12), (0, 0, 1), mat('plain', '#160d10', .5), 7, 'glasswork')
s.box((wx, -.42, 2.84), (4.7, .86, .07), mat('metal', '#4a4050', .8), .015, 'shop')
for q in np.linspace(-2.2, 2.2, 12): s.box((wx + q, -.42, 2.885), (.03, .84, .03), steel, 0, 'shop')
s.letters('音町ネオン工房', (wx, -.62, 3.02), .54, DELA, r=.012, group=2, power=8, aux0=0, color='#ff4f9a', face='#ff2f7a', obj='name', same=True)
s.box((wx, -.55, 2.96), (4.6, .05, .05), steel, 0, 'shop')
dx = -10.1
s.box((dx, -.05, 1.12), (1.12, .16, 2.24), steel, .02, 'door'); s.box((dx, -.10, 1.08), (.94, .10, 2.06), mat('metal', '#5a3440', .9), .015, 'door'); s.quad((dx, -.155, 1.62), .52, .52, mat('plain', '#ffc27a', .5, 0, 1.6, 2), obj='pane'); s.ball((dx + .36, -.19, 1.05), .032, mat('metal', '#c8a058', .4), 10, 'door')
s.box((dx, -.18, 2.5), (.16, .12, .10), steel, .01, 'door'); s.ball((dx, -.26, 2.45), .07, mat('plain', '#8fe8ff', .3, 1, 10, 3), 12, 'door')
s.quad((dx - .88, -.012, 1.75), .56, .80, mat('plain', '#e8e0e8', .8, flags=F_PRINT), pic='poster_cat', obj='prints'); s.quad((dx + .92, -.012, 1.82), .52, .74, mat('plain', '#d8d0d8', .8, flags=F_PRINT), pic='poster_live', turn=.03, obj='prints')
for k, (x, p) in enumerate(((-6.2, 'stickers'), (.9, 'poster_wave'), (4.7, 'poster_fm'), (11.6, 'poster_bath'), (12.35, 'poster_ramen'))): s.quad((x, -.255 if 0 else -.012, .84 if p == 'stickers' else 2.0), .52, .30 if p == 'stickers' else .74, mat('plain', '#b8b0c0', .9, flags=F_PRINT), pic=p, turn=R.uniform(-.05, .05), obj='prints')
# Old letters lean on the wall at the other end, one of them still works now and then
for ch, x, sz, tl, c, g, a in (('光', 15.7, 1.5, .10, '#38c8ff', 2, 4), ('電', 17.2, 1.2, -.16, '#ffb040', 2, 5)):
    with s.at(x, -.62, .10, tilt=('y', tl)): s.letters(ch, (0, 0, .1), sz, DELA, r=.018, group=g, power=5, aux0=a, color=c, face=c, obj='old', same=True)
# The yard ends at both sides: brick walls with a pipe and a lamp
for sx in (-1, 1):
    x = sx * (L - .05)
    for q in range(4):
        for z in (1.6, 4.8, 8.0): s.quad((x, -1.3 - 2.6 * q, z), 2.6, 3.2, mat('brick', '#3c3448', 1), '+x' if sx < 0 else '-x', obj='ends')
    s.box((x, -5.2, 9.7), (.4, 10.6, .2), conc, .02, 'ends'); s.pipe([(x - sx * .10, -1.4, 9.6), (x - sx * .10, -1.4, .2)], .055, rust, clips=steel, seg=8)
    s.box((x - sx * .06, -3.6, 1.2), (.14, 1.2, 2.4), mat('shutter', '#4a4458', 1), .015, 'ends'); s.box((x - sx * .12, -3.6, 2.62), (.10, .60, .16), steel, .01, 'ends'); s.tube([(x - sx * .19, -3.85, 2.6), (x - sx * .19, -3.35, 2.6)], .03, mat('plain', '#b06aff', .3, 3, 9, 4, F_TUBE), 7, 'ends')
    for q in range(3): s.box((x - sx * .22, -6.6 - .75 * q, .5 + .1 * (q % 2)), (.5, .62, 1.0 + .2 * (q % 2)), mat('metal', ('#5a4a6a', '#3a5a6a', '#6a4a4a')[q], .9), .02, 'ends')
# Ground
for i in range(19):
    for y in range(6): s.quad((-L + 1 + 2 * i, -.38 - 1 - 2 * y, 0), 2, 2, road, '+z', obj='ground')
s.box((0, -.52, .005), (2 * L, .24, .03), steel, 0, 'drain')
for i in range(int(2 * L / .5)): s.box((-L + .25 + i * .5, -.52, .022), (.03, .20, .012), dark, 0, 'drain', skip='bfk')
# Things in the yard
def crate(x, y, z, w, h, d, turn, c='#7a5a3c'):
    with s.at(x, y, z, turn=turn):
        m = mat('wood', c)
        for q in range(4): s.box((0, -d / 2, h * (q + .5) / 4), (w, .02, h / 4 - .015), m, 0, 'crates'); s.box((0, d / 2, h * (q + .5) / 4), (w, .02, h / 4 - .015), m, 0, 'crates'); s.box((-w / 2, 0, h * (q + .5) / 4), (.02, d, h / 4 - .015), m, 0, 'crates'); s.box((w / 2, 0, h * (q + .5) / 4), (.02, d, h / 4 - .015), m, 0, 'crates')
        for a in (-1, 1):
            for b in (-1, 1): s.box((a * (w / 2 - .025), b * (d / 2 - .025), h / 2), (.045, .045, h), m, 0, 'crates')
        s.box((0, 0, .02), (w, d, .02), m, 0, 'crates')
crate(-7.75, -2.0, 0, .8, .46, .6, .15); s.box((-7.75, -2.0, .475), (.82, .62, .025), wood, 0, 'crates', turn=.15); s.mark('cat', -7.75, -2.0, .49)
crate(2.6, -1.0, 0, 1.0, .5, .62, -.1); crate(1.1, -2.3, 0, .8, .44, .6, -.1); s.box((1.1, -2.3, .455), (.82, .62, .025), wood, 0, 'crates', turn=-.1); s.mark('cat', 1.1, -2.3, .47)
crate(9.2, -2.2, 0, .8, .50, .6, .3); s.box((9.2, -2.2, .515), (.82, .62, .025), wood, 0, 'crates', turn=.3); s.mark('cat', 9.2, -2.2, .53); crate(12.3, -.95, 0, .8, .62, .7, .3)
for q in range(9): s.tube([(3.0 + .05 * q, -.60 - .03 * (q % 3), .0), (3.25 + .05 * q, -.40, 1.5 + .13 * (q * 5 % 4))], .013, mat('plain', R.choice(['#c8d4dc', '#b8c8d8', '#d8c8d0']), .2), 6, 'rods')
for x, y, c in ((-8.75, -.95, '#3a7a8a'), (-8.4, -1.05, '#9a4a3a'), (7.7, -.9, '#3a7a8a')): s.lathe([(0, .11), (.95, .11), (1.06, .07), (1.1, .035), (1.2, .035)], (x, y, 0), (0, 0, 1), mat('metal', c, .8), 14, 'gas'); s.lathe([(0, .03), (.03, .06), (.06, .03)], (x, y, 1.2), (0, 0, 1), mat('metal', '#c8a058', .5), 8, 'gas')
for x, y in ((-1.6, -.95), (13.1, -1.0)): s.lathe([(0, .16), (.40, .12), (.43, .14), (.45, .14)], (x, y, 0), (0, 0, 1), mat('plain', R.choice(['#b83a4a', '#3a5ab8']), .5), 12, 'stools')
s.lathe([(0, .30), (.05, .32), (.82, .34), (.86, .36), (.88, .33)], (5.4, -1.0, 0), (0, 0, 1), mat('metal', '#5a6a7a', .8), 18, 'bin'); s.lathe([(0, .37), (.05, .36), (.12, .12), (.13, .02)], (5.4, -1.0, .88), (0, 0, 1), mat('metal', '#6a7a8a', .8), 18, 'bin')
# In front of the camera: posts with cables, they pass by as black shapes
for i, x in enumerate((-15.5, -8.2, -1.0, 6.4, 14.0)):
    s.cyl((x, -8.9, 0), (x, -8.9, 6.5), .09, dark, 10, 'posts'); s.box((x, -8.9, 5.8), (1.4, .08, .10), dark, 0, 'posts'); s.box((x + .1, -8.76, 3.4), (.4, .16, .6), dark, .02, 'posts')
for a, b in ((-15.5, -8.2), (-8.2, -1.0), (-1.0, 6.4), (6.4, 14.0)):
    for q in (-.6, 0, .6): s.wire((a + q, -8.9, 5.86), (b + q, -8.9, 5.86), .45, dark, .012, 14)
# Houses behind the yard: their windows know the song
for i, (x, y, w, h, c) in enumerate(((-16, 15, 9, 19, '#3a3450'), (-6.5, 22, 8, 27, '#2c3450'), (2.5, 17, 7, 16, '#40324c'), (11, 25, 10, 32, '#2f3050'), (20, 16, 8, 22, '#3a3048'), (-25, 24, 9, 30, '#30304a'), (-1.5, 38, 14, 40, '#28284a'))):
    s.quad((x, y, h / 2), w, h, mat('concrete', c, .8, aux=60 + i * 7, flags=F_HOUSE), obj='houses')
    for sx in (-1, 1): s.quad((x + sx * w / 2, y + 4, h / 2), 8, h, mat('concrete', c, .8, aux=61 + i * 7, flags=F_HOUSE), '+x' if sx > 0 else '-x', obj='houses')
    s.box((x, y + 4, h + .2), (w + .4, 8.4, .4), dark, 0, 'houses')
    s.tube([(x - w / 2, y - .1, h + .3), (x + w / 2, y - .1, h + .3)], .05, mat('plain', ('#ff3a9a', '#3ac8ff', '#8a4aff')[i % 3], .3, 5, 4, 0, F_TUBE), 6, 'crown')
    if i % 2 == 0: s.cyl((x + w * .3, y + 2, h), (x + w * .3, y + 2, h + 5), .05, dark, 6, 'masts'); s.ball((x + w * .3, y + 2, h + 5), .14, mat('plain', '#ff3020', .4, 3, 8, 12 + i % 4), 8, 'masts')
s.quad((7.6, 21, 14.5), 3.0, 4.0, mat('plain', '#ffffff', 1, 5, 2.4, 14, F_PRINT), pic='ad_eye', obj='ads'); s.quad((-11.0, 17, 13.0), 3.4, 4.56, mat('plain', '#ffffff', 1, 5, 2.4, 15, F_PRINT), pic='ad_moon', obj='ads')
for x in np.linspace(-15, 15, 11): s.mark('eye', x, -6.4, 1.6); s.mark('eye', x, -4.4, 1.2); s.mark('eye', x, -7.6, 3.2)
s.marks['probe_box'] = [[-16, -4.0, .1, 16, -.5, 1.7, 13, 3, 2]]
s.marks['density'] = {'ground': .8, 'houses': .4}
s.marks['sky'] = [[.55]]
s.finish()
