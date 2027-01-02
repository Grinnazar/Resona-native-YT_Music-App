"""Houses, towers and small things of the neon quarter for its progress bar, seen from the street.
Runs in Blender, with the building blocks and prints of `tools/neon-art`, see `neon.sh`:
neon_town.py -- <folder> [name ...]
One unit is one point of the bar. Every thing is rendered three times: without a lamp, only its
windows, only its signs. The bar switches them on one by one."""
import math, os, sys
import bpy
from mathutils import Vector
sys.path.insert(0, os.environ['NEON_TOOLS'])
from kit import *
FONT = os.path.abspath(os.path.join(os.path.dirname(__file__), '../../assets/fonts/DelaGothicOne.ttf'))
OUT, WANT = sys.argv[sys.argv.index('--') + 1], sys.argv[sys.argv.index('--') + 2:]
FINE = 5.0                      # pixels per point
WINDOWS, SIGNS = 0, 1           # who is switched on together
PINK, CYAN, VIOLET, WARM, RED, GREEN, BLUE, YELLOW = '#ff2f92', '#35dcff', '#a45cff', '#ffb060', '#ff3b30', '#3dffa8', '#4a7bff', '#ffd94a'

THINGS = {}


def thing(f):
    THINGS[f.__name__] = f
    return f


class House(Set):
    """In front is y = 0, the street is z = 0."""

    def wall(self, w, h, d=14, color='#4a4860', layer='plaster', x=0, z=0, y=0):
        self.box((x, y + d / 2, z + h / 2), (w, d, h), mat(layer, color, .9), .3, 'wall')

    def trim(self, x, z, w, h=.8, out=.9, color='#2b2a38'):
        self.box((x, -out / 2 + .1, z), (w, out, h), mat('concrete', color, .8), .1, 'trim')

    def window(self, x, z, w, h, color=WARM, power=1.9, cross=(1, 1), sill=True, y=0):
        self.quad((x, y - .06, z), w, h, mat('plain', color, .4, WINDOWS, power), obj='panes')
        f = mat('metal', '#1d1c28', .7)
        for q in (-1, 1): self.box((x + q * (w / 2 + .2), y - .2, z), (.4, .5, h + .8), f, 0, 'frames'); self.box((x, y - .2, z + q * (h / 2 + .2)), (w, .5, .4), f, 0, 'frames')
        for i in range(cross[0]): self.box((x - w / 2 + (i + 1) * w / (cross[0] + 1), y - .16, z), (.28, .3, h), f, 0, 'frames')
        for i in range(cross[1]): self.box((x, y - .16, z - h / 2 + (i + 1) * h / (cross[1] + 1)), (w, .3, .28), f, 0, 'frames')
        if sill: self.box((x, y - .6, z - h / 2 - .5), (w + 1.4, 1.2, .5), mat('concrete', '#5a586c', .9), .08, 'trim')

    def rows(self, xs, zs, w, h, colors, dark=.2, **kw):
        """Many windows; some people are already asleep."""
        for z in zs:
            for x in xs:
                self.window(x, z, w, h, self.rng.choice(colors), .10 if self.rng.random() < dark else 1.7 + .7 * self.rng.random(), **kw)

    def print(self, pic, x, z, w, h, power=1.7, y=-.9, group=SIGNS, frame='#23222e', rim=None):
        self.box((x, y + .5, z), (w + .9, .9, h + .9), mat('metal', frame, .7), .12, 'panels')
        self.quad((x, y - .02, z), w, h, mat('plain', '#ffffff', .5, group, power, 0, F_PRINT), pic=pic, obj='prints')
        if rim:
            a, b = w / 2 + .5, h / 2 + .5
            self.tube([(x - a, y - .2, z - b), (x + a, y - .2, z - b), (x + a, y - .2, z + b), (x - a, y - .2, z + b)], .22, mat('plain', rim, .3, SIGNS, 3.2, 0, F_TUBE), 6, 'tubes', closed=True)

    def words(self, text, x, z, size, color, face=None, y=-1.5, power=4.5, space=1.0, glow=.42):
        """Lit letters with a thin tube around them."""
        self.letters(text, (x, y, z), size, FONT, r=size * .012, face=face or color, group=SIGNS, power=power * glow / .16, color=color, space=space, fine=1.6)

    def column(self, text, x, z, size, color, back='#16141f', rim=None):
        """Letters under each other on a sign that sticks out."""
        n, step = len(text), size * 1.12
        a, b = size * .72, n * step / 2 + size * .2
        mid = z - b + size * .06
        self.box((x, -1.4, mid), (a * 2, 1.6, b * 2), mat('metal', back, .7), .2, 'panels')
        for i, c in enumerate(text): self.words(c, x, z - (i + .92) * step, size, color, y=-2.35)
        self.tube([(x - a, -2.3, mid - b), (x + a, -2.3, mid - b), (x + a, -2.3, mid + b), (x - a, -2.3, mid + b)], .2, mat('plain', rim or color, .3, SIGNS, 3.2, 0, F_TUBE), 6, 'tubes', closed=True)

    def line(self, pts, color, r=.24, group=SIGNS, power=3.2, closed=False):
        self.tube(pts, r, mat('plain', color, .3, group, power, 0, F_TUBE), 7, 'tubes', closed=closed)

    def ring(self, x, z, r, color, y=-.6, thick=.24, power=3.2, part=(0, 1)):
        t = np.linspace(part[0], part[1], 40, endpoint=part != (0, 1)) * math.tau
        self.line([(x + math.cos(a) * r, y, z + math.sin(a) * r) for a in t], color, thick, power=power, closed=part == (0, 1))

    def cooler(self, x, z):
        self.box((x, -.9, z), (3.0, 1.8, 2.2), mat('metal', '#8a8ca0', .8), .15, 'coolers')
        self.lathe([(0, .85), (.1, .85), (.1, .6), (0, .5)], (x - .3, -1.8, z), (0, -1, 0), mat('metal', '#3a3b48', .7), 14, 'coolers')

    def antenna(self, x, z, h, y=5, lamp=True):
        m = mat('metal', '#5b5d70', .7)
        self.tube([(x, y, z), (x, y, z + h)], .16, m, 5, 'masts', r2=.09)
        for q in (.5, .7, .9): self.box((x, y, z + h * q), (4.2 * (1.2 - q), .14, .18), m, 0, 'masts')
        if lamp: self.ball((x, y, z + h), .42, mat('plain', RED, .3, WINDOWS, 9), 8, 'beacons')

    def tank(self, x, z, r=2.6, h=4.2, y=5):
        wood, leg = mat('wood', '#6a5a5c', .9), mat('metal', '#3c3d4c', .7)
        for a in (-1, 1): self.box((x + a * r * .7, y - r * .7, z + 1), (.35, .35, 2.2), leg, 0, 'tank'); self.box((x + a * r * .7, y + r * .7, z + 1), (.35, .35, 2.2), leg, 0, 'tank')
        self.lathe([(0, r), (h, r), (h + 1.6, .1)], (x, y, z + 2), (0, 0, 1), wood, 18, 'tank')
        for q in (.2, .8): self.lathe([(h * q, r + .08), (h * q + .3, r + .08)], (x, y, z + 2), (0, 0, 1), leg, 18, 'tank')

    def tiles(self, w, z, d=6, rise=4.4, color='#3b4560', x=0):
        """A roof of round tiles that hangs over, with a small swing at both ends."""
        m, n = mat('tiles', color, .9), int(w / 1.5)
        for i in range(n + 1):
            u = i / n * 2 - 1; px = x + u * w / 2; up = .9 * abs(u) ** 4
            self.tube([(px, -2.2, z + up), (px, .4, z + rise * .36 + up), (px, d, z + rise + up * .6)], .62, m, 7, 'roof')
        self.tube([(x + (i / 12 * 2 - 1) * (w / 2 + .5), d, z + rise + .5 + .7 * abs(i / 12 * 2 - 1) ** 4) for i in range(13)], .7, m, 8, 'roof')
        self.box((x, .8, z + .5), (w - .6, 5, 1.0), mat('wood', '#3a2c34', .9), .1, 'roof')

    def lantern(self, x, z, r=1.5, color=RED):
        self.lathe([(-r * 1.2, r * .4), (-r, r * .72), (0, r), (r, r * .72), (r * 1.2, r * .4)], (x, -2.2, z), (0, 0, 1), mat('plain', color, .5, WINDOWS, 3.4), 16, 'lanterns')
        for q in (-1, 1): self.lathe([(-.16, r * .46), (.16, r * .46)], (x, -2.2, z + q * r * 1.22), (0, 0, 1), mat('plain', '#17141c', .6), 14, 'lanterns')
        self.tube([(x, -2.2, z + r * 1.3), (x, -2.2, z + r * 1.3 + 1.4)], .1, mat('plain', '#17141c', .6), 4, 'lanterns')

    def awning(self, x, z, w, a, b, out=3.2, drop=2.2):
        n = max(4, int(w / 2))
        for i in range(n):
            x0, x1 = x - w / 2 + i * w / n, x - w / 2 + (i + 1) * w / n
            self.add('awning', [(x0, 0, z), (x1, 0, z), (x1, -out, z - drop), (x0, -out, z - drop), (x1, -out, z - drop - .9), (x0, -out, z - drop - .9)], [(0, 3, 2, 1), (3, 5, 4, 2)], mat('plain', (a, b)[i % 2], .8))

    def balcony(self, x, z, w):
        m = mat('metal', '#3a3b4a', .7)
        self.box((x, -1.4, z), (w, 2.8, .5), mat('concrete', '#4b4a5c', .9), .08, 'balcony')
        self.tube([(x - w / 2, -2.7, z + 2.6), (x + w / 2, -2.7, z + 2.6)], .16, m, 5, 'balcony')
        for i in range(int(w / 1.1) + 1): self.box((x - w / 2 + i * w / int(w / 1.1), -2.7, z + 1.4), (.18, .18, 2.4), m, 0, 'balcony')

    def door(self, x, w=4, h=8, color='#ffd9a0', power=1.1):
        self.window(x, h / 2 + .2, w, h, color, power, (1, 0), sill=False)


# ------------------------------------------------------------------------------------------------ the old street
@thing
def street0(s):     # the record shop
    s.wall(38, 40, color='#443a56'); s.trim(0, 40, 39.6, 1.4, 1.6); s.trim(0, 26.6, 38.6, .8)
    s.rows([-12, 0, 12], [33], 6.4, 7, [WARM, VIOLET, '#ffcf90'], .1)
    s.box((0, -.7, 20.2), (35, 1.4, 11), mat('metal', '#17121f', .7), .2, 'panels')
    s.words('RESONA', 0, 18.4, 7.4, PINK, space=1.04); s.words('RECORDS', 0, 15.3, 2.9, CYAN)
    s.quad((-4, -.08, 6.6), 24, 10.6, mat('plain', '#ffd8a8', .5, WINDOWS, .5), obj='panes')
    for j in range(2):
        for i in range(5): s.quad((-13.4 + i * 4.7, -.5, 9.4 - j * 5), 4.1, 4.1, mat('plain', '#ffffff', .5, WINDOWS, 1.5, 0, F_PRINT), pic=f'sleeve{(i * 3 + j * 7) % 16}', obj='prints')
        s.box((-4, -.8, 7.0 - j * 5), (24, 1.2, .35), mat('wood', '#5a4650', .9), 0, 'shelf')
    s.box((-4, -.4, .7), (26, 1.0, 1.4), mat('plaster', '#5d3b56', .9), .1, 'trim')
    s.door(13.4, 5, 11, '#ffc88a', 1.4); s.line([(-18, -1.5, 13.6), (18, -1.5, 13.6)], PINK, .2); s.antenna(-14, 40, 9)


@thing
def street1(s):     # noodles
    s.wall(34, 21, color='#5a3a38', layer='wood'); s.wall(24, 15, 10, '#4c3a48', z=21, y=3)
    s.tiles(38, 20.4, 3, 3.2); s.tiles(27, 35.5, 9, 4.6)
    s.rows([-6, 6], [29.4], 8, 6, ['#ffd08a', '#ffb060'], 0, cross=(3, 1), y=2.9)
    s.quad((-2, -.08, 6.4), 25, 11.6, mat('plain', '#ff9a4a', .5, WINDOWS, 1.7), obj='panes')
    for i in range(7): s.box((-14 + i * 4, -.2, 6.4), (.4, .4, 12), mat('wood', '#3a2420', .9), 0, 'frames')
    s.quad((-2, -1.6, 13.4), 25, 6.4, mat('plain', '#ffffff', .7, WINDOWS, .75, 0, F_PRINT), pic='noren', obj='prints')
    for x in (-15.5, 12.6, 16): s.lantern(x, 14.4, 1.9)
    s.box((-2, -2.4, 3), (25, 3.6, .7), mat('wood', '#8a5a40', .9), .1, 'bar')
    for i in range(4): s.cyl((-10 + i * 5.4, -5, 0), (-10 + i * 5.4, -5, 2.0), .3, mat('metal', '#777a8c', .6), 7, 'stools'); s.cyl((-10 + i * 5.4, -5, 2.0), (-10 + i * 5.4, -5, 2.6), 1.1, mat('plain', '#a02c30', .5), 14, 'stools')
    s.column('ラーメン', -17.6, 39, 4.6, '#ffe9c4', '#b3202a', YELLOW)


@thing
def street2(s):     # flats with washing outside
    s.wall(22, 46, color='#4d5068'); s.trim(0, 46, 23.4, 1.2, 1.5); s.wall(8, 5, 6, '#3f4054', x=5, z=46, y=3)
    for i, z in enumerate((14, 24, 34)):
        s.rows([-5.4, 5.4], [z + 3.4], 5.4, 6, [WARM, '#9ad8ff', '#ffd3a0', VIOLET], .25); s.balcony(0, z - 1.6, 20)
        s.cooler((-8, 8, -8)[i], z + .4)
    for i, c in enumerate(('#c8506a', '#e8e0d0', '#5a86c8', '#e0b050')): s.quad((-4.6 + i * 2.6, -3.1, 23.4), 2.1, 2.9, mat('plain', c, .9), obj='washing')
    s.door(-5, 5, 9); s.print('machine_cyan', 5.4, 5, 4.9, 9.4, 1.5, -2.4, WINDOWS)
    s.tank(-5.4, 46); s.column('麻雀荘', 13.2, 40, 4.6, GREEN)


@thing
def street3(s):     # the café of the moon
    s.wall(28, 32, color='#3c3f66'); s.trim(0, 32, 29.4, 1.2, 1.4); s.trim(0, 17, 28.4, .6)
    s.rows([-9, 9], [24.6], 5.4, 7.4, ['#ffc98a', '#ffe0b0'], 0)
    s.lathe([(0, 4.4), (.6, 4.4), (.6, 3.8)], (0, -.1, 24.4), (0, -1, 0), mat('metal', '#23222e', .7), 30, 'frames', caps=False); s.lathe([(.1, 3.9), (.1, .1)], (0, -.1, 24.4), (0, -1, 0), mat('plain', '#ffd08a', .5, WINDOWS, 1.9), 30, 'panes', caps=False)
    s.ring(0, 24.4, 5.2, YELLOW, part=(.12, .88)); s.awning(-3, 15.4, 21, '#d64a72', '#f0e4d0')
    s.window(-3, 6.4, 19, 8.6, '#ffb870', 1.8, (3, 0)); s.door(10.6, 4.4, 10); s.print('sign_cafe', 0, 35.6, 20, 4.2, 1.6, 1)
    for x in (-9.4, -3, 3.4): s.lantern(x, 9.6, 1.0, '#ffcf80')
    s.box((-15, -3, 2.4), (4, .5, 4.8), mat('wood', '#3a3036', .9), .1, 'board')


@thing
def street4(s):     # the bath house, with its chimney
    s.wall(36, 18, color='#6a6270'); s.wall(20, 10, 9, '#5c5466', z=20, y=2)
    s.tiles(40, 18, 5, 4.6, '#2f5468'); s.tiles(24, 30, 9, 5.6, '#2f5468')
    s.rows([-6, 0, 6], [25.4], 3.8, 4.4, ['#ffd9a0'], 0, y=1.9)
    s.lathe([(0, 2.0), (30, 1.4), (30, 1.0)], (13, 9, 22), (0, 0, 1), mat('brick', '#80505a', .9), 16, 'chimney'); s.ball((13, 9, 52.6), .5, mat('plain', RED, .3, WINDOWS, 9), 8, 'beacons')
    s.quad((0, -.2, 6.4), 15, 11, mat('plain', '#ffc890', .5, WINDOWS, 1.6), obj='panes')
    for i in range(3): s.quad((-4.6 + i * 4.6, -1.0, 9.6), 4.3, 5, mat('plain', ('#2a5ad0', '#d03a5a', '#2a5ad0')[i], .8, WINDOWS, .5), obj='noren')
    s.ring(0, 35.6, 3.2, CYAN, y=-2.6)
    for q in (-1.2, 0, 1.2): s.line([(q + .5 * math.sin(k * 1.1), -2.8, 34.6 + k * .75) for k in range(8)], PINK, .22)
    s.rows([-13, 13], [9], 5, 6, ['#9ad8ff'], 0); s.column('月の湯', -20.4, 31, 5, CYAN, '#101a3c')


@thing
def street5(s):     # a shop that has closed, with a picture on its shutter
    s.wall(27, 27, color='#574550', layer='brick'); s.trim(0, 27, 28.4, 1, 1.3)
    s.print('shutter_art', 0, 7.6, 21, 10.6, .10, -.4, WINDOWS); s.box((0, -.8, 14.6), (23, 1.8, 2), mat('shutter', '#4a4c5c', .9), .2, 'panels')
    s.rows([-8, 0, 8], [20.8], 5, 6, [WARM, '#ffcf90', CYAN], .34); s.tank(6, 27, 3, 5)
    s.line([(-12, -1.8, 13), (12, -1.8, 13)], VIOLET, .26); s.print('poster_cat', -9, 34.2, 7.6, 10, 1.4, 1.5, rim=PINK); s.antenna(-2, 27, 11); s.cooler(11, 16.4)


# ------------------------------------------------------------------------------------------------ the centre
@thing
def centre0(s):     # the moon drinks soda
    s.wall(34, 24, color='#34324c'); s.trim(0, 24, 35, 1.2, 1.4); s.rows([-12, -4, 4, 12], [18], 5, 6.6, ['#9ad8ff', WARM, '#c8a0ff'], .2)
    s.print('ad_moon', 0, 42, 24, 32, 1.5, 1, rim=CYAN)
    for x in (-10, 0, 10): s.box((x, 3, 25.6), (.8, .8, 4), mat('metal', '#3c3d4c', .7), 0, 'legs')
    s.window(-4, 6.6, 24, 9.6, '#ffd0a0', 1.6, (3, 0)); s.door(12.6, 5, 11, '#bfe8ff', 1.6); s.line([(-16.6, -1.2, 12.8), (16.6, -1.2, 12.8)], PINK, .3)


@thing
def centre1(s):     # somebody is watching
    s.wall(30, 52, color='#2b3a4c'); s.trim(0, 52, 31, 1.2, 1.4); s.print('ad_eye', 0, 36.4, 21, 28, 1.5, -1, rim=PINK)
    s.rows([-10, -3.4, 3.4, 10], [18.2], 4.6, 4.4, ['#9ad8ff', '#7adfd8', WARM], .3); s.print('sign_game', 0, 12.2, 24, 5.6, 1.6, -1.6); s.window(0, 5, 26, 8.4, '#8fe8ff', 1.7, (4, 0)); s.antenna(-10, 52, 9); s.antenna(8, 52, 6)


@thing
def centre2(s):     # a hotel for hearts
    s.wall(26, 48, color='#4c2f4e'); s.trim(0, 48, 27.4, 1.4, 1.6)
    s.rows([-8, 0], [16, 24.6, 33.2, 41.8], 5, 5.6, ['#ff9ac0', '#ffb8a0', VIOLET], .2)
    t = np.linspace(0, math.tau, 40, endpoint=False)
    s.line([(.52 * 16 * math.sin(a) ** 3 * .62 - 1, 1.5, 56 + .32 * (13 * math.cos(a) - 5 * math.cos(2 * a) - 2 * math.cos(3 * a) - math.cos(4 * a))) for a in t], PINK, .34, closed=True)
    s.line([(.34 * 16 * math.sin(a) ** 3 * .62 - 1, 1.5, 56 + .21 * (13 * math.cos(a) - 5 * math.cos(2 * a) - 2 * math.cos(3 * a) - math.cos(4 * a))) for a in t], RED, .26, closed=True)
    s.column('ホテル', 9.4, 45, 7, '#ff6ab4', '#2a0f2c', VIOLET); s.awning(-3, 12.4, 14, '#b02c6a', '#7a1c50'); s.door(-3, 8, 9, '#ffb0a0', 1.8)
    for x in (-10.4, 6.4): s.lantern(x, 6, 1.2, '#ff8aa8')


@thing
def centre3(s):     # sing along
    s.wall(28, 44, color='#3a2c58'); s.trim(0, 44, 29.4, 1.2, 1.5); s.trim(0, 13.6, 29, .8)
    s.rows([-9.4, -1.6], [20, 29, 38], 5.6, 6, [VIOLET, '#ff8ac8', '#8fd8ff'], .15); s.column('カラオケ', 9, 43.4, 6, YELLOW, '#3c1a78', PINK)
    s.print('poster_live', -9, 6.4, 7.2, 9.6, 1.2, -.7); s.door(0, 7, 11, '#ff9ad8', 1.7); s.print('poster_wave', 9, 6.4, 7.2, 9.6, 1.2, -.7)
    for i in range(5): s.ring(-5.4, 50.6, 1.0 + i * .95, (PINK, YELLOW, PINK, VIOLET, CYAN)[i], 1.6, .2)


@thing
def centre4(s):     # a wall of loudspeakers
    s.wall(30, 40, color='#22202e'); s.trim(0, 40, 31, 1.2, 1.4); dark, cone = mat('leather', '#1b1922', .8), mat('plain', '#3a3846', .6)
    for x, z, r in ((-7.4, 9.4, 6.2), (7.4, 9.4, 6.2), (-7.4, 24, 6.2), (7.4, 24, 6.2), (-10, 35, 2.8), (0, 35, 2.8), (10, 35, 2.8)):
        s.lathe([(0, r), (.9, r), (.9, r * .86), (-.0, r * .80)], (x, -.1, z), (0, -1, 0), mat('metal', '#50526a', .6), 32, 'rims', caps=False); s.lathe([(.5, r * .82), (.1, r * .34), (.8, r * .30), (1.2, .1)], (x, -.1, z), (0, -1, 0), cone, 32, 'cones', caps=False)
        s.ring(x, z, r + .4, CYAN if r > 5 else PINK, -.9, .24)
    s.words('OTO', 0, 42, 8, YELLOW, face=PINK, y=1)


@thing
def centre5(s):     # the tower with the clock
    s.wall(20, 40, color='#46425a'); s.wall(15, 14, 11, '#3a3650', z=40, y=1.5); s.trim(0, 40, 21.4, 1.4, 1.6)
    s.lathe([(0, 6), (.5, 6), (.5, 5.4)], (0, 1.4, 47), (0, -1, 0), mat('metal', '#23222e', .7), 34, 'frames', caps=False); s.lathe([(.2, 5.5), (.2, .1)], (0, 1.4, 47), (0, -1, 0), mat('plain', '#ffe0b0', .5, WINDOWS, 1.6), 34, 'panes', caps=False)
    s.ring(0, 47, 6.4, PINK, .8)
    for a, l in ((.9, 3.0), (2.4, 4.4)): s.tube([(0, .9, 47), (math.sin(a) * l, .9, 47 + math.cos(a) * l)], .3, mat('plain', '#1a1620', .5), 5, 'hands')
    s.rows([-5.6, 0, 5.6], [18, 26, 34], 3.6, 5.4, [WARM, '#ffcf90', '#9ad8ff'], .25); s.print('sign_hotel', 0, 12, 18, 3.8, 1.5, -1.4); s.door(0, 7, 8.6, '#ffc88a', 1.5)


# ------------------------------------------------------------------------------------------------ between the towers
def tower(s, w, h, color, tints, style):
    s.wall(w, h, 16, color, 'concrete')
    if style == 0:
        for z in np.arange(6, h, 4.4): s.quad((0, -.05, z), w - 1.6, 2.2, mat('plain', '#0c0c14', .3), obj='glass')
        for z in np.arange(6, h, 4.4):
            for x in np.arange(-w / 2 + 2, w / 2 - 1, 2.6):
                if s.rng.random() < .62: s.quad((x, -.1, z), 2.1, 1.8, mat('plain', s.rng.choice(tints), .4, WINDOWS, 1.2 + s.rng.random()), obj='panes')
            s.box((0, -.5, z + 1.7), (w + 1, 1.2, .5), mat('concrete', '#2c2d3c', .8), 0, 'slabs')
    elif style == 1:
        n = int(w / 3.4)
        for i in range(n + 1): s.box((-w / 2 + i * w / n, -.7, h / 2), (.6, 1.6, h + 2), mat('concrete', '#2a2938', .8), 0, 'fins')
        for i in range(n):
            for z in np.arange(4, h - 2, 3.2):
                if s.rng.random() < .55: s.quad((-w / 2 + (i + .5) * w / n, -.1, z), w / n - 1.2, 2.2, mat('plain', s.rng.choice(tints), .4, WINDOWS, 1.1 + s.rng.random()), obj='panes')
    else:
        n = int(w / 5)
        for i in range(n):
            for z in np.arange(3.4, h - 2, 5.4):
                o = s.rng.choice([0, .8, 1.6]); x = -w / 2 + (i + .5) * w / n
                s.box((x, .6 - o, z), (w / n - .5, 4, 4.8), mat('plaster', s.rng.choice(['#6a6878', '#565566', '#7a7486']), .9), .3, 'cells')
                s.lathe([(0, 1.55), (.2, 1.5), (.2, 1.2)], (x, -1.4 - o, z), (0, -1, 0), mat('metal', '#23222e', .7), 18, 'frames', caps=False)
                if s.rng.random() < .8: s.lathe([(.05, 1.3), (.05, .1)], (x, -1.4 - o, z), (0, -1, 0), mat('plain', s.rng.choice(tints), .4, WINDOWS, 2.4), 18, 'panes', caps=False)


@thing
def tower0(s):
    tower(s, 24, 62, '#33364c', ['#7adfff', '#5ab4ff', WARM], 0); s.column('未来', 8, 58, 9, CYAN, '#0c1a2c'); s.line([(-12.6, -1.2, 0), (-12.6, -1.2, 62)], CYAN, .34); s.line([(-12, -1.6, 23), (12, -1.6, 23)], PINK, .3)


@thing
def tower1(s):
    tower(s, 20, 64, '#3c3550', ['#ff9ad0', WARM, VIOLET], 1); s.box((0, 5, 40), (23, 14, 2.4), mat('metal', '#2a2b36', .7), .2, 'slabs'); s.line([(-11.8, -2.4, 40), (11.8, -2.4, 40)], VIOLET, .36); s.line([(-11.8, -2.4, 12), (11.8, -2.4, 12)], VIOLET, .3)


@thing
def tower2(s):
    tower(s, 26, 58, '#2c2b38', ['#ffb060', '#5ad8ff', '#ff5ab0'], 2); s.antenna(-6, 58, 8); s.column('音町', -15.4, 46, 6.4, PINK)


@thing
def tower3(s):      # works: ducts, stairs, slits of light
    s.wall(26, 60, 14, '#2f3a40', 'metal')
    for x, r in ((-9.4, 1.2), (-6, .8), (8, 1.5)): s.tube([(x, -1.2, 0), (x, -1.2, 60)], r, mat('metal', '#6c7084', .7), 12, 'ducts'); [s.cyl((x, -1.2, z), (x, -1.2, z + .9), r * 1.2, mat('metal', '#3a3b48', .7), 12, 'ducts') for z in range(4, 60, 11)]
    for z, w, c in ((8, 9, WARM), (17, 7, '#ff8a3a'), (27, 10, CYAN), (36, 8, WARM), (46, 10, '#ff8a3a'), (54, 7, CYAN)): s.box((1, -.8, z), (w, 1.8, 5.4), mat('shutter', '#474a5a', .9), .2, 'works'); s.box((1, -1.8, z + 1), (w - 1.6, .2, .9), mat('plain', c, .4, WINDOWS, 4), 0, 'slits')
    s.line([(11.6, -2, 60), (11.6, -2, 34), (14, -2, 31), (14, -2, 0)], '#ff7a2a', .34)


@thing
def tower4(s):      # houses on houses
    for x, z, w, h, c in ((-4, 0, 22, 18, '#5a4450'), (4, 18, 20, 15, '#44506a'), (-5, 33, 17, 13, '#5c4a66'), (3, 46, 15, 12, '#3f5a60')):
        s.wall(w, h, 14, c, x=x, z=z); s.trim(x, z + h, w + 1.4, .9, 1.4); s.rows([x - w * .27, x + w * .24], [z + h * .5], w * .27, h * .46, [WARM, '#ffd3a0', CYAN, '#ff9ac0'], .1); s.cooler(x + w * .42, z + h * .3)
    s.print('tall_denki', -13.4, 36, 4.6, 17.4, 1.7, -2); s.print('sign_records', -4, 14.6, 18, 3.4, 1.6, -1.2); s.antenna(5, 58, 6)


# ------------------------------------------------------------------------------------------------ small things in front
@thing
def bit0(s):        # two machines with cold drinks
    for x, p in ((-3.6, 'machine_cyan'), (3.6, 'machine_red')):
        s.box((x, 1.8, 6.4), (6.4, 4.4, 12.6), mat('metal', '#d8dce8' if x < 0 else '#c83a44', .6), .3, 'machines'); s.quad((x, -.45, 6.6), 5.8, 11.6, mat('plain', '#ffffff', .5, WINDOWS, 1.6, 0, F_PRINT), pic=p, obj='prints')


@thing
def bit1(s):        # a lamp over the street
    m = mat('metal', '#55586c', .7); s.tube([(-2, 0, 0), (-2, 0, 21), (-1, 0, 23.6), (3, 0, 24.4)], .34, m, 8, 'post'); s.lathe([(0, .8), (1.4, .8), (1.8, .4)], (-2, 0, 0), (0, 0, 1), m, 12, 'post')
    s.box((4.6, 0, 24.3), (4.6, 1.6, .7), m, .2, 'post'); s.box((4.6, 0, 23.85), (3.8, 1.2, .24), mat('plain', '#fff0d0', .4, WINDOWS, 12), 0, 'bulbs')


@thing
def bit2(s):        # the pole that holds all the wires
    m = mat('wood', '#5c5258', .9); s.tube([(0, 0, 0), (0, 0, 34)], .62, m, 8, 'pole', r2=.45)
    for z, w in ((31, 11), (27.6, 8)): s.box((0, 0, z), (w, .7, .7), m, .05, 'pole'); [s.cyl((x, 0, z + .3), (x, 0, z + 1.5), .3, mat('plain', '#c8ccd8', .3), 8, 'caps') for x in np.linspace(-w / 2 + .5, w / 2 - .5, 4)]
    s.cyl((1.7, 0, 20.4), (1.7, 0, 24.8), 1.4, mat('metal', '#7c8090', .7), 14, 'barrel'); s.print('label', -.2, 9, 3, 3 * .62, 1.2, -1.4); s.column('月', 2.8, 18.6, 3.4, '#fff0c0', '#1c3c9a', CYAN)


@thing
def bit3(s):        # traffic light
    m = mat('metal', '#4b4e60', .7); s.tube([(0, 0, 0), (0, 0, 17)], .36, m, 8, 'post'); s.box((0, -.3, 19.6), (3.0, 2, 7.4), mat('metal', '#1d1e28', .7), .4, 'box')
    for z, c, p in ((22, RED, .4), (19.6, YELLOW, .3), (17.2, GREEN, 8)): s.lathe([(.05, .95), (.05, .1)], (0, -1.3, z), (0, -1, 0), mat('plain', c, .4, SIGNS, p), 18, 'eyes', caps=False); s.lathe([(0, 1.1), (1.2, 1.1)], (0, -1.3, z), (0, -1, 0), mat('metal', '#1d1e28', .7), 16, 'box', caps=False)


@thing
def bit4(s):        # a kiosk
    s.box((0, 3, 7), (13, 7, 14), mat('metal', '#a83a5c', .8), .4, 'wall'); s.awning(0, 14.6, 14.4, '#f0e4d0', '#d64a72', 4.4, 2); s.window(0, 7.4, 10.6, 5.6, '#ffd9a0', 2, (0, 0), y=-.5)
    for i in range(6): s.quad((-4.4 + i * 1.76, -.9, 3.2), 1.6, 2.1, mat('plain', '#ffffff', .6, WINDOWS, .9, 0, F_PRINT), pic=('poster_fm', 'poster_bath', 'poster_live', 'poster_cat', 'poster_ramen', 'poster_wave')[i], obj='prints')
    s.box((0, 3, 14.8), (14, 8, .8), mat('metal', '#5c2038', .8), .2, 'wall'); s.words('FM88', 0, 16, 4.4, YELLOW, y=1)


@thing
def bit5(s):        # posters on a wall
    s.box((0, 1, 5.6), (19, 1.6, 11.2), mat('brick', '#5a4450', .9), .1, 'wall'); s.trim(0, 11.4, 20, .8, 1.2)
    for i, p in enumerate(('poster_ramen', 'poster_fm')): s.quad((-5.4 + i * 7.2, .1, 5.9), 6.4, 8.4, mat('plain', '#ffffff', .8, WINDOWS, .5, 0, F_PRINT), pic=p, obj='prints')
    s.line([(5.6, -.2, 2.4), (8.4, -.2, 5.6), (5.8, -.2, 5.6), (8.0, -.2, 9.4)], YELLOW, .26)


@thing
def bit6(s):        # the sign of the underground
    m = mat('metal', '#4b4e60', .7); s.box((0, 1, 9), (1, .8, 18), m, .1, 'post'); s.box((0, .6, 19), (15, 1.4, 5.4), mat('metal', '#1d1e28', .7), .3, 'box'); s.print('station', 0, 19, 14, 4.2, 1.5, -.3); s.line([(-7.4, -.6, 15.9), (7.4, -.6, 15.9)], PINK, .24)


# ------------------------------------------------------------------------------------------------ pictures
def nodes(on):
    """Only the lamps of these groups burn."""
    for m in bpy.data.materials:
        if m.get('power') and m.use_nodes:
            for n in m.node_tree.nodes:
                if n.type == 'MATH' and n.operation == 'MULTIPLY_ADD':
                    p = m['power'] if m['group'] in on else 0.0
                    n.inputs[1].default_value, n.inputs[2].default_value = p * (1 - LIGHT), p * LIGHT


def begin():
    bpy.ops.wm.read_homefile(use_empty=True, use_factory_startup=True)
    sc = bpy.context.scene
    p = bpy.context.preferences.addons['cycles'].preferences
    p.compute_device_type = 'OPTIX'; p.get_devices()
    for d in p.devices: d.use = d.type == 'OPTIX'
    sc.render.engine = 'CYCLES'; sc.cycles.device = 'GPU'; sc.cycles.samples = 64; sc.cycles.use_denoising = True; sc.cycles.max_bounces = 4; sc.cycles.denoiser = 'OPTIX'
    sc.render.film_transparent = True; sc.render.image_settings.color_mode = 'RGBA'
    sc.view_settings.view_transform = 'AgX'; sc.view_settings.look = 'AgX - Punchy'; sc.view_settings.exposure = .3
    c = bpy.data.objects.new('cam', bpy.data.cameras.new('cam')); sc.collection.objects.link(c); sc.camera = c
    sc.world = bpy.data.worlds.new('w'); sc.world.use_nodes = True
    return sc, c


def frame(sc, c, wide, tall, eye=18, far=260):
    """The front at y = 0 is exactly FINE pixels per point, the street lies 4 points above the lower edge."""
    w, h = int(wide * FINE), int(tall * FINE)
    sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = w, h, 100
    c.location = (0, -far, eye); c.rotation_euler = (math.pi / 2, 0, 0); c.data.clip_end = 900
    c.data.sensor_fit = 'HORIZONTAL'; c.data.sensor_width = 36; c.data.lens = 36 * far / wide
    c.data.shift_y = ((tall / 2 - 4) - eye) / wide


def lamp(sc, at, color, power, size):
    l = bpy.data.lights.new('l', 'AREA'); l.energy, l.color, l.size = power, color, size
    o = bpy.data.objects.new('l', l); o.location = at; sc.collection.objects.link(o)
    o.rotation_euler = (Vector((0, 0, 20)) - Vector(at)).to_track_quat('-Z', 'Y').to_euler()
    return o


if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    for n, (name, make) in enumerate(THINGS.items()):
        if WANT and name not in WANT: continue
        sc, cam = begin(); import kit; kit._mats.clear()
        s = House(name, 40 + n); make(s); s.finish()
        frame(sc, cam, 72, 78)
        bg = next((q for q in sc.world.node_tree.nodes if q.type == 'BACKGROUND'), None) or sc.world.node_tree.nodes.new('ShaderNodeBackground')
        out = next((q for q in sc.world.node_tree.nodes if q.type == 'OUTPUT_WORLD'), None) or sc.world.node_tree.nodes.new('ShaderNodeOutputWorld')
        sc.world.node_tree.links.new(bg.outputs[0], out.inputs[0]); bg.inputs[0].default_value = (.10, .11, .30, 1)
        sun = [lamp(sc, (-70, -60, 90), (.35, .45, 1), 60000, 50), lamp(sc, (80, -40, 50), (1, .25, .65), 26000, 40)]
        # What the signs of the neighbours throw onto the walls.
        near = [lamp(sc, (-46, -52, 6), *[((1, .12, .5), 26000), ((.1, .55, 1), 26000), ((.5, .2, 1), 30000)][n % 3], 30), lamp(sc, (50, -46, 10), *[((.2, .45, 1), 20000), ((1, .2, .55), 20000), ((1, .4, .15), 18000)][n % 3], 30)]
        for kind, on in (('dark', ()), ('win', (WINDOWS,)), ('sign', (SIGNS,))):
            nodes(on); bg.inputs[1].default_value = .55 if kind == 'dark' else 0
            for o in sun: o.hide_render = kind != 'dark'
            for o in near: o.hide_render = kind != 'win'
            sc.render.filepath = f'{OUT}/{name}-{kind}.png'; bpy.ops.render.render(write_still=True)
