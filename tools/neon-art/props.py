from kit import *
# In props the lamp group says what the light is: 0 burns by itself (colour from the app), 1 is part of the paint.
G = lambda c, p=1.0: mat('plain', c, 1, 0, p)
P = lambda c, p=.6: mat('plain', c, 1, 1, p)


def ring(s, obj, c, prof, m, seg=40): s.lathe(prof, c, (0, -1, 0), m, seg, obj, caps=False)


def holed(s, obj, x, z0, z1, zc, r, y, m):
    """Front plate from z0 to z1 with a round hole."""
    a = np.unique(np.concatenate([np.linspace(-math.pi, math.pi, 57)[:-1], [math.atan2(q - zc, p) for p in (-x, x) for q in (z0, z1)]])); n = len(a); c, t = np.cos(a), np.sin(a)
    k = np.minimum(np.where(np.abs(c) > 1e-9, x / np.maximum(np.abs(c), 1e-9), 1e9), np.where(t > 0, (z1 - zc) / np.maximum(t, 1e-9), (zc - z0) / np.maximum(-t, 1e-9)))
    v = [(c[i] * r, y, zc + t[i] * r) for i in range(n)] + [(c[i] * k[i], y, zc + t[i] * k[i]) for i in range(n)]
    s.add(obj, v, [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)], m)


def speaker(write):
    """A tower with three cones; faces -y, stands on the ground, 3.5 wide, 7.8 high."""
    s = Set('speaker', 3)
    body, dark, felt, chrome, cone, rub = mat('leather', '#17161c', 1.0), mat('plain', '#0b0b0f', .8), mat('leather', '#0d0d11', 1.3), mat('metal', '#8f93a2', .7), mat('leather', '#24232b', 1.0), mat('plain', '#101015', .7)
    s.box((0, .1, 3.9), (3.5, 2.5, 7.8), body, .07, 'case', skip='f')
    for z0, z1, zc, r in ((.06, 3.2, 1.72, 1.32), (3.2, 5.64, 4.42, 1.02), (5.64, 7.72, 6.36, .535)): holed(s, 'case', 1.69, z0, z1, zc, r, -1.21, felt)
    for z in (.13, 7.67): s.box((0, .1, z), (3.6, 2.6, .2), rub, .05, 'case')
    for x in (-1, 1):
        for z in (.12, 7.68): s.box((x * 1.68, -1.1, z), (.3, .3, .34), chrome, .06, 'corners')
        s.box((x * 1.77, .2, 5.2), (.06, .5, .9), dark, .02, 'corners'); s.pipe([(x * 1.8, -.02, 5.0), (x * 1.9, -.02, 5.05), (x * 1.9, -.02, 5.45), (x * 1.8, -.02, 5.5)], .035, chrome, 'corners', 8)
    for name, r, z, d in (('low', 1.32, 1.72, .55), ('mid', 1.02, 4.42, .42), ('high', .55, 6.36, .2)):
        y = -1.21
        ring(s, 'frames', (0, y, z), [(-.02, r * 1.10), (.05, r * 1.10), (.075, r * 1.075), (.075, r * .985), (.03, r * .965), (-.06, r * .965)], chrome, 56)
        ring(s, 'light', (0, y, z), [(.05, r * 1.112), (.072, r * 1.112), (.072, r * 1.145), (.02, r * 1.145)], G('#ffffff'), 56)
        for k in range(8 if r > .8 else 6):
            a = (k + .5) * math.tau / (8 if r > .8 else 6); s.cyl((math.cos(a) * r * 1.03, y - .07, z + math.sin(a) * r * 1.03), (math.cos(a) * r * 1.03, y - .1, z + math.sin(a) * r * 1.03), .035, dark, 8, 'frames')
        # The part that moves: rubber roll, paper cone with ribs, dust cap.
        roll = [(.0 + .10 * r * math.sin(t), r * (.965 - .15 * (1 - math.cos(t)) / 2)) for t in np.linspace(0, math.pi, 9)]
        ring(s, name + '.roll', (0, y, z), roll, rub, 56)
        n = 26; prof = []
        for i in range(n + 1):
            k = i / n; prof.append((-(d * k ** .82) + (.012 * r if i % 2 and 0 < i < n else 0), r * (.815 - .52 * k)))
        ring(s, name + '.cone', (0, y, z), prof, cone, 56)
        cap = [(-d + r * .20 * math.cos(t) - .0, r * .305 * math.sin(t)) for t in np.linspace(math.pi / 2, 0.02, 9)]
        ring(s, name + '.cap', (0, y, z), cap, mat('plain', '#1d1c24', .5), 40); ring(s, name + '.glow', (0, y, z), [(-d + .012, r * .335), (-d + .035, r * .325), (-d + .03, r * .305)], G('#ffffff'), 40)
    # Bass port, name plate, screws, tape and stickers: somebody has carried this around.
    for x in (-1.32, 1.32):
        s.lathe([(0, .17), (.04, .17), (.04, .135), (-.3, .12)], (x, -1.21, 6.95), (0, -1, 0), rub, 24, 'case', caps=False); s.quad((x, -1.0, 6.95), .3, .3, mat('plain', '#020203'), obj='case')
    s.box((0, -1.23, 7.3), (1.1, .03, .2), dark, .01, 'case'); s.letters('RESONA', (0, -1.25, 7.235), .17, '/usr/share/fonts/urw-base35/URWGothic-Demi.otf', r=.0, face=None, group=1, power=.5, color='#c8c8d8', obj='plate') if False else None
    for z in (2.98, 5.66): s.box((0, -1.215, z), (3.2, .02, .03), dark, .005, 'case')
    write(s, [('low', (0, -1.21, 1.72)), ('mid', (0, -1.21, 4.42)), ('high', (0, -1.21, 6.36))])


def car_shape(s, prof, w, m, obj='body', pinch=.82, seg=5):
    """prof: outline seen from the side (y forward = -y, z). Closed with round shoulders."""
    p = np.array(prof, float); n = len(p); rows = [(-1, .72, .80), (-.93, .93, .96), (-.72, 1, 1), (0, 1, 1), (.72, 1, 1), (.93, .93, .96), (1, .72, .80)]
    mid = p.mean(0); v = []
    for x, ky, kz in rows: v += [(x * w * (1 if q[1] < mid[1] + .12 else pinch), mid[0] + (q[0] - mid[0]) * (.5 + .5 * ky), mid[1] + (q[1] - mid[1]) * (.55 + .45 * kz)) for q in p]
    f = [(i * n + k, i * n + (k + 1) % n, (i + 1) * n + (k + 1) % n, (i + 1) * n + k) for i in range(len(rows) - 1) for k in range(n)]
    f += [tuple(range(n))[::-1], tuple((len(rows) - 1) * n + k for k in range(n))]
    s.add(obj, v, f, m, smooth=True)


def lamps(s, w, front, back, z, zb):
    for x in (-1, 1):
        s.box((x * w * .62, front, z), (w * .5, .05, .07), G('#fff2dc', 1), .015, 'headlight'); s.box((x * w * .62, front + .02, z), (w * .58, .06, .15), mat('plain', '#08080c', .4), .03, 'trim')
    s.box((0, back, zb), (w * 1.55, .05, .05), mat('plain', '#ff1430', 1, 1, 1.0), .012, 'tail'); s.box((0, back - .02, zb), (w * 1.7, .06, .13), mat('plain', '#08080c', .4), .03, 'trim')


def jets(s, places, r, hot='#66e0ff'):
    for x, y in places:
        s.lathe([(0, r * .8), (.05, r), (.17, r), (.2, r * .85)], (x, y, .02), (0, 0, 1), mat('metal', '#5a5d6a', .8), 18, 'jets', caps=False)
        s.lathe([(0, r * .1), (.0, r * .78)], (x, y, .05), (0, 0, 1), mat('plain', hot, 1, 1, 1.0), 18, 'jets', caps=False)


def car(write):
    """A low wedge from the eighties that lost its wheels. 4.4 long, faces -y."""
    s = Set('car', 5); paint, dark, glass, chrome = mat('metal', '#3a3d4c', .55), mat('plain', '#0c0c12', .5), mat('plain', '#0a1420', .15), mat('metal', '#9a9eb0', .5)
    car_shape(s, [(-2.2, .42), (-2.12, .60), (-1.2, .78), (-.55, .84), (1.7, .92), (2.15, .86), (2.2, .52), (1.9, .30), (-1.9, .28)], .98, paint)
    car_shape(s, [(-.75, .82), (.05, 1.27), (.95, 1.30), (1.75, .92), (1.0, .80)], .82, glass, 'cabin', .78)
    s.box((0, .62, 1.305), (1.02, .75, .035), paint, .015, 'body'); s.box((0, .2, .2), (1.5, 3.2, .16), dark, .05, 'under')
    for x in (-1, 1):
        s.box((x * .99, .1, .50), (.03, 3.3, .05), G('#ffffff', 1), .01, 'line'); s.box((x * .97, -.05, .72), (.05, 1.3, .015), dark, 0, 'trim'); s.box((x * .97, .62, .60), (.05, .015, .34), dark, 0, 'trim'); s.box((x * .97, -.62, .60), (.05, .015, .30), dark, 0, 'trim')
        s.box((x * 1.04, -.38, .93), (.16, .1, .09), paint, .03, 'trim')
    for k in range(5): s.box((0, 1.2 + k * .13, 1.12 - k * .065), (1.15, .06, .02), dark, .005, 'trim')
    s.box((0, 2.02, 1.10), (1.75, .24, .035), paint, .015, 'wing'); [s.box((x * .72, 2.02, .98), (.04, .18, .22), dark, .01, 'wing') for x in (-1, 1)]
    lamps(s, .98, -2.16, 2.19, .56, .72); jets(s, ((-.72, -1.35), (.72, -1.35), (-.72, 1.45), (.72, 1.45)), .27)
    write(s, ground=False)


def cab(write):
    """The flying taxi: tall, round, with a sign on its roof."""
    s = Set('cab', 6); paint, dark, glass = mat('metal', '#c8961e', .7), mat('plain', '#0c0c12', .5), mat('plain', '#0a1420', .15)
    car_shape(s, [(-2.1, .45), (-2.05, .74), (-1.45, .92), (-.9, .96), (1.55, .98), (2.05, .9), (2.1, .5), (1.8, .30), (-1.8, .30)], .95, paint)
    car_shape(s, [(-1.0, .94), (-.55, 1.48), (.9, 1.52), (1.45, .98), (.4, .9)], .84, glass, 'cabin', .86); s.box((0, .2, 1.53), (1.3, 1.25, .05), paint, .02, 'body')
    for x in (-1, 1):
        for y in (-.28, .52): s.box((x * .80, y, 1.24), (.06, .07, .54), paint, .015, 'body')
        for k in range(12): s.box((x * .965, -1.35 + k * .24, .60 + .05 * (k % 2)), (.02, .12, .05), dark, 0, 'trim')
        s.box((x * .96, .1, .44), (.03, 3.0, .035), G('#ffffff', 1), .01, 'line')
    s.box((0, .1, 1.68), (.72, .26, .24), mat('plain', '#ffe9a8', 1, 1, .9), .05, 'sign'); s.box((0, .1, 1.57), (.8, .32, .04), dark, .01, 'trim'); s.box((0, .2, .22), (1.5, 3.1, .16), dark, .05, 'under')
    lamps(s, .95, -2.06, 2.09, .66, .74); jets(s, ((-.7, -1.3), (.7, -1.3), (-.7, 1.4), (.7, 1.4)), .28, '#ffb060'); write(s, ground=False)


def van(write):
    """A small freight ship of the air: a box with a screen on each side."""
    s = Set('van', 7); paint, dark, glass, rust = mat('metal', '#46506a', .9), mat('plain', '#0c0c12', .5), mat('plain', '#0a1420', .15), mat('rust', '#6a5a5a')
    s.box((0, .55, 1.3), (2.1, 3.5, 2.0), paint, .10, 'body'); car_shape(s, [(-2.5, .5), (-2.45, 1.1), (-1.9, 2.05), (-1.2, 2.15), (-1.15, .35), (-2.2, .33)], 1.0, paint, 'nose', .92)
    s.quad((0, -2.23, 1.62), 1.55, .78, glass, obj='trim', tilt=-.52); s.box((0, .3, .22), (1.7, 4.4, .2), dark, .06, 'under')
    for x in (-1, 1):
        s.quad((x * 1.062, .55, 1.42), 3.0, 1.35, G('#ffffff', 1), '+x' if x > 0 else '-x', obj='screen', pic=(0, 0, 1, 1)); s.box((x * 1.03, .55, 1.42), (.05, 3.16, 1.5), dark, .02, 'trim'); s.box((x * 1.05, .3, .46), (.03, 4.0, .05), G('#ffffff', 1), .01, 'line')
        s.cyl((x * .8, 1.9, 2.3), (x * .8, .2, 2.3), .10, rust, 10, 'trim')
    lamps(s, 1.0, -2.47, 2.31, .72, .62); jets(s, ((-.8, -1.7), (.8, -1.7), (-.8, 1.7), (.8, 1.7), (-.8, 0), (.8, 0)), .30); write(s, ground=False, screens=('screen',))


def drone(write):
    """Small, carries a parcel."""
    s = Set('drone', 8); body, dark, box = mat('metal', '#5a6072', .7), mat('plain', '#0c0c12', .5), mat('plain', '#b08a5a', 1.2)
    s.box((0, 0, .18), (.34, .46, .12), body, .04, 'body'); s.ball((0, -.2, .16), .07, dark, 12, 'eye'); s.ball((0, -.255, .16), .03, G('#ffffff', 1), 8, 'eye_')
    for x in (-1, 1):
        for y in (-1, 1):
            s.tube([(x * .14, y * .18, .2), (x * .42, y * .4, .25)], .018, dark, 6, 'arms'); s.lathe([(0, .19), (.04, .2), (.05, .19)], (x * .45, y * .42, .24), (0, 0, 1), dark, 18, 'arms', caps=False); s.lathe([(0, .01), (.0, .17)], (x * .45, y * .42, .27), (0, 0, 1), mat('plain', '#8898b0', .3, 1, .12), 14, 'arms', caps=False); s.ball((x * .45, y * .42, .22), .022, G('#ffffff', 1), 6, 'tips')
    s.box((0, 0, -.06), (.3, .3, .26), box, .015, 'parcel'); s.box((0, 0, -.06), (.31, .05, .27), mat('plain', '#d8c8a0'), 0, 'parcel'); write(s, ground=False)


def rings(s, obj, prof, m, seg=14, close=''):
    """prof: (height, half width, half depth, y of the middle). A body with an oval section."""
    v = [(math.cos(i / seg * math.tau) * a, y + math.sin(i / seg * math.tau) * b, z) for z, a, b, y in prof for i in range(seg)]
    f = [(k * seg + i, k * seg + (i + 1) % seg, (k + 1) * seg + (i + 1) % seg, (k + 1) * seg + i) for k in range(len(prof) - 1) for i in range(seg)]
    if 't' in close: f.append(tuple((len(prof) - 1) * seg + i for i in range(seg)))
    if 'b' in close: f.append(tuple(range(seg))[::-1])
    s.add(obj, v, f, m, smooth=True)


def strap(write):
    """A strap to hold on to; it hangs from 0, 0, 0."""
    s = Set('strap', 3); band, ring_ = mat('plain', '#c9c4d0', .5), mat('plain', '#f0e8e0', .35)
    s.box((0, 0, -.015), (.05, .045, .05), mat('metal', '#7a7e8c', .4), .008, 'clip')
    for y in (-.006, .006): s.box((0, y, -.165), (.036, .005, .27), band, 0, 'band')
    s.box((0, 0, -.30), (.046, .026, .05), mat('plain', '#8a8494', .4), .008, 'knot')
    p = [(-.012, -.325), (-.030, -.345), (-.082, -.445), (-.084, -.462), (-.070, -.476), (.070, -.476), (.084, -.462), (.082, -.445), (.030, -.345), (.012, -.325)]
    s.tube([(x, 0, z) for x, z in p], .0095, ring_, 8, 'ring', closed=True)
    write(s, ground=False)


def can(write):
    """An empty can, lying along x; the middle is 0, 0, 0."""
    s = Set('can', 4); red, tin = mat('plain', '#d02848', .3), mat('metal', '#c8ccd8', .3)
    s.lathe([(-.060, .024), (-.058, .027), (-.050, .033), (.046, .033), (.056, .027), (.060, .027), (.0585, .025)], (0, 0, 0), (1, 0, 0), red, 22, 'can')
    s.lathe([(-.0585, .001), (-.0590, .023)], (0, 0, 0), (1, 0, 0), tin, 22, 'can', caps=False); s.lathe([(.0575, .025), (.0570, .001)], (0, 0, 0), (1, 0, 0), tin, 22, 'can', caps=False)
    for a in range(3): s.box((.0, .0332 * math.cos(a * math.tau / 3), .0332 * math.sin(a * math.tau / 3)), (.07, .012, .012), mat('plain', '#f4ead8', .4), .003, 'mark')
    write(s, ground=False)


def walker(write):
    """Somebody in a long raincoat under an umbrella whose shaft is a lamp. 1.7 tall, faces -y. Mostly seen from above."""
    s = Set('walker', 5)
    coat, dark, boot, skin = mat('leather', '#2b2d3a', .55), mat('leather', '#17181f', .8), mat('leather', '#1b1a22', .4), mat('leather', '#8a6a5a', 1)
    rings(s, 'body.coat', [(.40, .245, .215, .01), (.44, .25, .22, .01), (.70, .215, .180, .005), (.98, .190, .142, 0), (1.18, .215, .150, -.005), (1.34, .225, .140, -.005), (1.43, .190, .115, 0), (1.49, .095, .085, .005)], coat, 14)
    rings(s, 'body.in', [(.42, .22, .19, .01), (.43, .02, .02, .01)], dark, 10)
    # hood
    rings(s, 'body.hood', [(1.44, .100, .095, .015), (1.52, .118, .125, .015), (1.62, .122, .140, .012), (1.71, .098, .115, .018), (1.765, .045, .055, .03), (1.775, .005, .008, .035)], coat, 12); s.ball((0, -.055, 1.60), .088, skin, 10, 'body.face')
    # right arm goes up to the shaft, the left one holds a bag
    s.tube([(-.215, .0, 1.38), (-.27, -.03, 1.13), (-.10, -.17, 1.10), (.03, -.19, 1.17)], .058, coat, 8, 'body.arm'); s.ball((.045, -.19, 1.18), .042, skin, 8, 'body.hand')
    s.tube([(.215, .0, 1.38), (.265, .03, 1.10), (.27, -.03, .86)], .055, coat, 8, 'body.arm'); s.ball((.27, -.035, .82), .040, skin, 8, 'body.hand')
    s.box((.285, -.03, .60), (.09, .30, .30), mat('leather', '#5a2f3c', .7), .02, 'body.bag'); s.pipe([(.285, -.12, .74), (.285, -.10, .81), (.285, .04, .81), (.285, .06, .74)], .009, dark, 'body.bag', 5)
    for sx, n in ((1, 'leg.L'), (-1, 'leg.R')):
        s.tube([(sx * .085, .015, .62), (sx * .085, .02, .10)], .066, dark, 8, n + '.leg', r2=.050)
        rings(s, n + '.boot', [(.0, .052, .135, -.045), (.05, .054, .138, -.045), (.09, .050, .105, -.03), (.13, .048, .062, .012), (.24, .056, .062, .018)], boot, 10, 'b')
    # umbrella: eight panels that hang a little between the ribs
    X, Y, T, R_, D = .045, -.17, 2.17, .62, .27
    V, F, U = [], [], []; A, K = 4, 6
    def cloth(p, r):
        t = p * 8 % 1; sag = math.sin(t * math.pi); a = p * math.tau
        rr = R_ * r * (1 - sag * (1 - math.cos(math.pi / 8)) * (.35 + .65 * r)) * (1 - .035 * sag * r * r)
        return (X + math.cos(a) * rr, Y + math.sin(a) * rr, T - D * r ** 1.75 + .022 * sag * r * (1 - r) * 2)
    for p in range(8 * A):
        for k in range(K):
            b = len(V); a0, a1, r0, r1 = p / (8 * A), (p + 1) / (8 * A), k / K, (k + 1) / K
            V += [cloth(a0, max(r0, .02)), cloth(a0, r1), cloth(a1, r1), cloth(a1, max(r0, .02))]; F.append((b, b + 1, b + 2, b + 3)); U.append([(r0, p / A), (r1, p / A), (r1, (p + 1) / A), (r0, (p + 1) / A)])
    s.add('umbrella.silk', V, F, mat('plain', '#ffffff', .25), smooth=True, uvs=U)
    s.tube([(X, Y, 1.24), (X, Y, 2.12)], .013, mat('plain', '#ffffff', .3, 0, 1), 6, 'umbrella.glow'); s.tube([(X, Y, 1.02), (X, Y, 1.24)], .017, dark, 6, 'umbrella.grip'); s.lathe([(0, .016), (.05, .012), (.12, .004)], (X, Y, T - .005), (0, 0, 1), mat('metal', '#c8ccd8', .4), 7, 'umbrella.tip')
    for i in range(8):
        a = i / 8 * math.tau; p = [(X + math.cos(a) * R_ * r, Y + math.sin(a) * R_ * r, T - D * r ** 1.75 - .012) for r in (.03, .35, .68, 1.0)]
        s.tube(p, .004, mat('metal', '#a8acb8', .5), 4, 'umbrella.ribs', caps=False); s.ball(p[-1], .011, mat('metal', '#c8ccd8', .4), 6, 'umbrella.ribs')
    write(s, [('body', (0, 0, .95)), ('leg.L', (.085, .015, .82)), ('leg.R', (-.085, .015, .82)), ('umbrella', (X, Y, 1.18))], silk=('umbrella.silk',))


def loft(s, obj, rows, paint, seg=12, side=1):
    """A body along y. rows: (y, half width, half height, height of its middle, x of its middle). paint(y, up) gives the material of a face."""
    turn = -1 if (rows[0][0] < rows[-1][0]) == (side > 0) else 1      # faces have to look outwards
    ring = [k / seg * math.tau for k in range(seg)]; v = [(side * ((r[4] if len(r) > 4 else 0) + math.cos(a) * r[1]), r[0], r[3] + math.sin(a) * r[2]) for r in rows for a in ring]; by = {}
    for i in range(len(rows) - 1):
        for k in range(seg): by.setdefault(paint((rows[i][0] + rows[i + 1][0]) / 2, math.sin((k + .5) / seg * math.tau)), []).append((i * seg + k, i * seg + (k + 1) % seg, (i + 1) * seg + (k + 1) % seg, (i + 1) * seg + k)[::turn])
    for m, f in by.items(): s.add(obj, v, f, m, smooth=True)


def feather(s, obj, lead, trail, top, under, z=0.0, thick=.004, side=1, arch=0.0):
    """A thin wing between two edges, given as points (x, y); thickest a third behind the leading edge."""
    v = []
    for (a, b), (c, d) in zip(lead, trail):
        up = z + arch * math.sin(min(a / .26, 1) * math.pi)
        for q, h in ((0, 0), (.32, thick), (1, 0), (.32, -thick * .4)): v.append((side * (a + (c - a) * q), b + (d - b) * q, up + h))
    n = len(lead) - 1
    s.add(obj, v, [(i * 4 + p, i * 4 + q, i * 4 + 4 + q, i * 4 + 4 + p)[::-side] for i in range(n) for p, q in ((0, 1), (1, 2))], top, smooth=True)
    s.add(obj, v, [(i * 4 + p, i * 4 + 4 + p, i * 4 + 4 + q, i * 4 + q)[::-side] for i in range(n) for p, q in ((0, 3), (3, 2))], under, smooth=True)


def swallow(write):
    """A swallow in flight, faces -y, half a metre from tip to tip. It has two pairs of wings: `fold` lies on its back, `wing` is spread. The app shows one of them."""
    s = Set('swallow', 9)
    blue, black, cream, red, grey, bill = mat('plain', '#16265c', .55), mat('plain', '#12162a', .8), mat('plain', '#f3e9da', 1.5), mat('plain', '#b4441f', 1.5), mat('plain', '#8a8894', 1.3), mat('plain', '#08080c', .5)
    loft(s, 'body', [(-.050, .017, .017, .012), (-.040, .025, .026, .008), (-.020, .033, .034, .001), (.005, .0345, .0345, -.001), (.030, .030, .029, .001), (.055, .021, .020, .005), (.080, .012, .010, .009), (.100, .004, .003, .010)], lambda y, up: blue if up > -.02 or y < -.026 else cream)
    loft(s, 'head', [(-.036, .017, .018, .013), (-.050, .0235, .024, .015), (-.066, .0245, .0235, .016), (-.080, .018, .017, .015), (-.088, .010, .0085, .0125), (-.092, .006, .005, .0115)], lambda y, up: red if y < -.086 or up < -.3 else blue)
    loft(s, 'head', [(-.090, .0062, .0045, .0115), (-.098, .003, .0022, .0105), (-.105, .0006, .0005, .0095)], lambda y, up: bill, 6)
    for k, n in ((1, 'L'), (-1, 'R')):
        s.ball((k * .0205, -.071, .0205), .0038, mat('plain', '#020203', .2), 8, 'head.eye')
        loft(s, 'fold.' + n, [(-.040, .003, .006, .010, .024), (-.026, .007, .017, .011, .030), (.010, .0075, .021, .013, .033), (.050, .006, .017, .015, .026), (.095, .004, .011, .015, .014), (.140, .0025, .006, .014, .003), (.178, .001, .0015, .013, -.008)], lambda y, up: blue if y < .03 else black, 8, k)
        feather(s, 'tail.' + n, [(.009, .078), (.017, .115), (.029, .165), (.040, .220), (.0465, .285)], [(0, .078), (.001, .120), (.010, .160), (.0335, .215), (.0455, .284)], blue, grey, .010, .0022, k)
        feather(s, 'wing.' + n, [(.018, -.030), (.045, -.040), (.080, -.048), (.112, -.046)], [(.018, .046), (.045, .038), (.080, .030), (.112, .022)], blue, grey, .016, .0055, k, .012)
        feather(s, 'tip.' + n, [(.110, -.046), (.140, -.038), (.175, -.018), (.212, .014), (.243, .050), (.268, .090)], [(.110, .022), (.140, .021), (.175, .028), (.212, .044), (.243, .066), (.268, .0905)], black, grey, .016, .0045, k, .012)
    both = [(n + '.' + a, (k * x, y, z), *up) for a, k in (('L', 1), ('R', -1)) for n, x, y, z, up in (('fold', .02, -.03, .011, ()), ('tail', .0, .080, .010, ()), ('wing', .020, .0, .017, ()), ('tip', .111, -.012, .026, (f'wing.{a}',)))]
    write(s, [('head', (0, -.040, .013)), *both], ground=False)


PROPS = {'swallow': swallow, 'strap': strap, 'can': can, 'walker': walker, 'speaker': speaker, 'car': car, 'cab': cab, 'van': van, 'drone': drone}
