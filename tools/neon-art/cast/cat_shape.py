"""The cat's body as sculpted distance field. (x side, s forward, z up), metres. Landmarks come from skeleton measurements."""
import numpy as np
from sdf import Field, Cone, Ell, Trunk, rot, frame, spline, pchip

# Joints of the neutral stance (left side; x is mirrored).
J = dict(
    scap=(0.024, 0.070, 0.256), shoulder=(0.036, 0.118, 0.190), elbow=(0.0375, 0.056, 0.128), wrist=(0.0290, 0.070, 0.034),
    fball=(0.0290, 0.083, 0.012), ftip=(0.0290, 0.105, 0.007),
    hip=(0.026, -0.150, 0.208), knee=(0.0400, -0.092, 0.132), hock=(0.0340, -0.178, 0.062),
    hball=(0.0345, -0.153, 0.012), htip=(0.0345, -0.127, 0.007),
)
H0 = np.array([0.0, 0.1930, 0.2760])      # middle of the head
HS = 1.10                                  # size of the head
TAIL = [(-0.186, 0.228), (-0.220, 0.215), (-0.256, 0.199), (-0.292, 0.185), (-0.328, 0.175), (-0.364, 0.169), (-0.400, 0.167), (-0.435, 0.169), (-0.468, 0.174)]
TAIL_R = [0.0118, 0.0098, 0.0088, 0.0082, 0.0078, 0.0074, 0.0069, 0.0060, 0.0040]

EYE_C = np.array([0.0172, 0.0182, 0.0050]) * HS; EYE_R = 0.0108 * HS
EYE_FWD = np.array([0.27, 0.95, 0.05]); EYE_SLANT = 17.0     # degrees, outer corner higher
EAR = dict(base=np.array([0.0188, -0.0070, 0.0170]) * HS, up=np.array([0.36, -0.10, 1.0]), open=np.array([0.40, 0.92, 0.0]), height=0.0545 * HS, width=0.0182 * HS, depth=0.0135 * HS)


def h(x, f, u):
    """Head coordinates in millimetres to the body's space."""
    return H0 + np.array([x, f, u]) * 1e-3 * HS


def torso(F):
    F.add(Trunk([
        (0.146, 0.2060, 0.1900, 0.006), (0.139, 0.2230, 0.1680, 0.0180), (0.124, 0.2380, 0.1480, 0.0275), (0.100, 0.2490, 0.1335, 0.0335),
        (0.070, 0.2520, 0.1245, 0.0370), (0.035, 0.2475, 0.1205, 0.0400), (0.000, 0.2430, 0.1220, 0.0415), (-0.035, 0.2425, 0.1285, 0.0405),
        (-0.070, 0.2450, 0.1390, 0.0370), (-0.105, 0.2480, 0.1505, 0.0335), (-0.140, 0.2460, 0.1610, 0.0335), (-0.168, 0.2375, 0.1730, 0.0295),
        (-0.188, 0.2260, 0.1890, 0.0210), (-0.199, 0.2150, 0.2020, 0.0080)], egg=0.10, power=2.12), 0.004)
    # breast bone, belly skin that hangs a little
    F.add(Cone((0, 0.126, 0.176), (0, 0.040, 0.1320), 0.0165, 0.0130), 0.016)
    F.add(Ell((0, -0.090, 0.1510), (0.0180, 0.0400, 0.0100)), 0.014)
    # long back muscles left and right of the spine
    F.add(Cone((0.0110, -0.150, 0.2400), (0.0125, 0.020, 0.2350), 0.0105, 0.0100, flat=((0, 0, 1), 0.9)), 0.010)


def neck(F):
    F.add(Cone((0, 0.098, 0.2100), (0, 0.140, 0.2400), 0.0370, 0.0300, flat=((1, 0, 0), 0.84)), 0.020)
    F.add(Cone((0, 0.140, 0.2400), (0, 0.172, 0.2660), 0.0300, 0.0260, flat=((1, 0, 0), 0.92)), 0.012)
    F.add(Cone((0, 0.040, 0.2310), (0, 0.154, 0.2700), 0.0115, 0.0185), 0.020)      # nape
    F.add(Cone((0.012, 0.126, 0.1950), (0.0140, 0.172, 0.2540), 0.0120, 0.0115), 0.014)   # neck muscle down to the breast


def foreleg(F):
    sc, sh, el, wr = (np.array(J[k]) for k in ('scap', 'shoulder', 'elbow', 'wrist'))
    side = ((1, 0, 0), 0.62)
    F.add(Cone((0.0200, 0.071, 0.2450), (0.0310, 0.108, 0.1990), 0.0140, 0.0190, flat=side), 0.016)          # shoulder blade
    F.add(Cone((0.0215, 0.047, 0.2340), (0.0300, 0.092, 0.1960), 0.0110, 0.0150, flat=side), 0.016)          # muscle behind its spine
    F.add(Ell((0.0325, 0.1130, 0.1880), (0.0120, 0.0180, 0.0230), rot((1, 0, 0), 32)), 0.018)                 # point of the shoulder
    # from here on the arm is a shape of its own: at the top one with the body, the elbow hangs free beside the breast
    A = F.twin()
    A.add(Cone((0.0315, 0.074, 0.2060), (0.0355, 0.051, 0.1440), 0.0205, 0.0112, flat=((1, 0, 0), 0.62)), 0.015)  # triceps
    A.add(Cone((0.0335, 0.110, 0.1820), (0.0370, 0.064, 0.1330), 0.0170, 0.0128, flat=((1, 0, 0), 0.74)), 0.012)
    A.add(Ell((0.0368, 0.0445, 0.1345), (0.0060, 0.0072, 0.0092)), 0.007)                                       # tip of the elbow
    A.add(Cone((0.0375, 0.0610, 0.1290), (0.0305, 0.0690, 0.0600), 0.0134, 0.0082, bulge=0.0016, at=0.25, flat=((1, 0, 0), 0.86)), 0.008)
    A.add(Cone((0.0360, 0.0510, 0.1260), (0.0295, 0.0635, 0.0560), 0.0088, 0.0058), 0.007)                      # flexors behind the forearm
    A.add(Cone((0.0305, 0.0690, 0.0600), (0.0290, 0.0705, 0.0330), 0.0082, 0.0084), 0.005)
    A.add(Ell((0.0290, 0.0620, 0.0370), (0.0034, 0.0032, 0.0042)), 0.0035)                                      # small pad behind the wrist
    paw(A, 0.0290, 0.0705, 0.0330, 0.0830, 0.0135, 1.0, 0.0)
    ramp = lambda z, a, b: (lambda u: u * u * (3 - 2 * u))(np.clip((z - a) / (b - a), 0, 1))
    global ARM
    ARM = F.merge(A, lambda z: 0.0030 + 0.0130 * ramp(z, 0.156, 0.182), lambda z: 0.0042 - 0.040 * ramp(z, 0.153, 0.176))


def paw(F, x, s0, z0, s1, z1, k, turn):
    """Middle hand and four toes; k = size, turn = degrees outwards."""
    c, sn = np.cos(np.radians(turn)), np.sin(np.radians(turn))
    P = lambda dx, ds, z: (x + (dx * c + ds * sn) * k, s1 + (-dx * sn + ds * c) * k, z)
    F.add(Cone((x, s0, z0), (x, s1 - 0.003, z1 + 0.0015), 0.0084 * k, 0.0090 * k, flat=((1, 0, 0), 1.12)), 0.004)
    F.add(Ell(P(0, 0.001, 0.0100 * k), (0.0128 * k, 0.0100 * k, 0.0088 * k)), 0.004)
    for dx, reach, up in ((-0.0096, 0.0150, 0.0), (-0.0033, 0.0205, 0.0008), (0.0034, 0.0200, 0.0008), (0.0097, 0.0138, 0.0)):
        a, b, t = P(dx * 0.86, 0.002, 0.0118 * k), P(dx * 1.02, reach - 0.0072, 0.0116 * k + up), P(dx * 1.06, reach, 0.0066 * k)
        F.add(Cone(a, b, 0.0046 * k, 0.0050 * k), 0.0020)
        F.add(Cone(b, t, 0.0050 * k, 0.0056 * k), 0.0016)
    F.add(Ell(P(0, -0.0005, 0.0050 * k), (0.0088 * k, 0.0075 * k, 0.0046 * k)), 0.0025)        # big pad


def hindleg(F):
    side = lambda f: ((1, 0, 0), f)
    F.add(Cone((0.0245, -0.140, 0.2110), (0.0360, -0.099, 0.1390), 0.0365, 0.0165, bulge=0.002, flat=side(0.52)), 0.016)   # thigh
    F.add(Cone((0.0225, -0.168, 0.2030), (0.0350, -0.130, 0.1230), 0.0235, 0.0105, flat=side(0.62)), 0.014)                # hamstrings
    F.add(Cone((0.0230, -0.108, 0.2030), (0.0370, -0.090, 0.1400), 0.0170, 0.0118, flat=side(0.70)), 0.014)                # front of the thigh, flank fold
    F.add(Ell((0.0395, -0.0900, 0.1330), (0.0110, 0.0118, 0.0145), rot((1, 0, 0), -28)), 0.009)                              # knee
    F.add(Cone((0.0385, -0.1000, 0.1260), (0.0352, -0.1440, 0.0880), 0.0142, 0.0078, bulge=0.0012, at=0.3, flat=side(0.84)), 0.008)
    F.add(Cone((0.0370, -0.1180, 0.1240), (0.0350, -0.1500, 0.0960), 0.0125, 0.0060, flat=side(0.76)), 0.008)               # calf
    F.add(Cone((0.0352, -0.1440, 0.0880), (0.0340, -0.1765, 0.0625), 0.0078, 0.0074), 0.005)
    F.add(Cone((0.0350, -0.1430, 0.0935), (0.0340, -0.1855, 0.0690), 0.0060, 0.0048), 0.0110)
    F.add(Cone((0.0350, -0.1500, 0.0855), (0.0340, -0.1780, 0.0675), 0.0052, 0.0050), 0.0060)                                # heel tendon
    F.add(Ell((0.0340, -0.1865, 0.0675), (0.0056, 0.0056, 0.0080)), 0.006)                                                    # heel
    F.add(Cone((0.0340, -0.1790, 0.0600), (0.0343, -0.1580, 0.0190), 0.0080, 0.0078), 0.004)
    paw(F, 0.0345, -0.1610, 0.0240, -0.1530, 0.0130, 0.97, 4.0)


def tail(F):
    a = np.array(TAIL); u = np.arange(len(a)); v = np.linspace(0, len(a) - 1, 33)
    p = np.stack([v * 0, spline(u, a[:, 0], v), spline(u, a[:, 1], v)], 1); r = pchip(u, TAIL_R, v)
    F.add(Cone((0, -0.158, 0.2290), p[0], 0.0170, r[0]), 0.012)
    for i in range(32):
        F.add(Cone(p[i], p[i + 1], r[i], r[i + 1]), 0.006 if i < 3 else 0.0015)


def eye_frame(slant=True):
    """Columns: side (outwards along the lids), forward, up. The pupil uses the upright one, the lids the slanted one."""
    R = frame(EYE_FWD, (0, 0, 1))
    return R @ rot((0, 1, 0), -EYE_SLANT) if slant else R


def head(F):
    mm = 1e-3 * HS
    E = lambda c, r, k, R=None: F.both(Ell(h(*c), np.array(r) * mm, R), k * mm)
    C = lambda a, b, ra, rb, k, **kw: F.both(Cone(h(*a), h(*b), ra * mm, rb * mm, **kw), k * mm)
    E((0, -7, 8.0), (27.0, 30, 24.0), 6)                       # skull
    E((0, 8, 11), (20.5, 18, 17.0), 9)                         # forehead
    E((19.6, 2, -4.0), (13.2, 21, 13.5), 8, rot((0, 0, 1), 16))    # cheek bone
    E((14.5, -4, -13.0), (14.5, 17, 11.5), 8)                  # chewing muscle
    E((20.0, 9.5, 4.0), (9.5, 11, 13.0), 7, rot((0, 0, 1), 20))    # temple behind the eye
    C((0, 14, 13.5), (0, 39.8, 0.4), 8.4, 4.7, 8)              # bridge of the nose
    C((6.5, 15, 5), (4.6, 32, -5.0), 7.0, 4.6, 7)              # its flanks down to the lids
    C((0, 14, -8), (0, 31, -10.5), 17.0, 10.5, 8)               # muzzle root
    E((8.0, 33.6, -11.0), (9.4, 10.6, 8.0), 2.4, rot((0, 0, 1), 22))   # whisker pads
    E((0, 41.2, -2.0), (5.9, 4.0, 3.9), 2.2)                   # nose
    C((0, 30.5, -18.6), (13.5, -3, -17.0), 7.0, 8.5, 6)        # lower jaw
    E((0, 32.4, -18.8), (8.8, 7.6, 6.0), 2.4)                    # chin
    E((15.0, 15.5, 15.5), (10.5, 9.0, 5.4), 7, rot((0, 1, 0), 14))    # brow
    F.add(Ell(H0 + EYE_C, (EYE_R + 0.0013,) * 3), 0.0060)      # lids: a skin over the eyeball
    F.cut(Cone(h(0, 44.5, -6.0), h(0, 41.0, -15.0), 0.7 * mm, 0.9 * mm), 0.0022)       # groove below the nose
    F.cut(Cone(h(0, 41.5, -14.6), h(9.5, 35.0, -17.2), 0.9 * mm, 0.8 * mm), 0.0020)    # mouth
    F.cut(Cone(h(9.5, 35.0, -17.2), h(16.5, 21.5, -15.6), 0.8 * mm, 0.4 * mm), 0.0020)
    F.cut(Ell(h(3.3, 44.8, -2.8), np.array((1.3, 1.6, 1.1)) * mm), 0.0012)              # nostrils


def build(res=0.001):
    F = Field((-0.01, -0.480, -0.004), (0.062, 0.290, 0.350), res)
    torso(F); hindleg(F); foreleg(F); neck(F); tail(F); head(F)
    return F.mesh()
