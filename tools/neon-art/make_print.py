"""Everything that is printed in the quarter: signs, posters, sleeves, machine fronts. One atlas, plus the places of all pictures."""
import json, math, os, random
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter
K = 2                       # drawn twice as large
N = 2048
T = os.environ['NEON_TOOLS']; R = T + '/../../assets/fonts/'
CJK = '/usr/share/fonts/google-noto-sans-cjk-vf-fonts/NotoSansCJK-VF.ttc'
def dela(s): return ImageFont.truetype(R + 'DelaGothicOne.ttf', int(s * K))
def onest(s): return ImageFont.truetype(R + 'Onest-Bold.ttf', int(s * K))
def noto(s, w=700):
    f = ImageFont.truetype(CJK, int(s * K), index=0); f.set_variation_by_axes([w]); return f
atlas = Image.new('RGB', (N * K, N * K), (40, 40, 44))
rects = {}
PINK, HOT, CYAN, VIOLET, INK, CREAM, ORANGE, YELL, NAVY, MINT = (255, 74, 190), (255, 20, 140), (60, 225, 255), (110, 60, 255), (14, 12, 26), (250, 240, 222), (255, 120, 50), (255, 205, 70), (24, 26, 74), (90, 240, 190)

class Card:
    def __init__(s, name, x, y, w, h, bg):
        s.name, s.x, s.y, s.w, s.h = name, x, y, w, h
        s.im = Image.new('RGB', (w * K, h * K), bg); s.d = ImageDraw.Draw(s.im)
    def text(s, t, x, y, font, fill, anchor='mm', stroke=0, sfill=None, spacing=0):
        if spacing:
            w = sum(font.getlength(c) for c in t) + spacing * K * (len(t) - 1)
            cx = x * K - w / 2
            for c in t:
                s.d.text((cx, y * K), c, font=font, fill=fill, anchor='lm'); cx += font.getlength(c) + spacing * K
            return
        s.d.text((x * K, y * K), t, font=font, fill=fill, anchor=anchor, stroke_width=stroke * K, stroke_fill=sfill)
    def tate(s, t, x, y, font, fill, step):
        for i, c in enumerate(t):
            if c == 'ー':
                g = Image.new('L', (int(font.size * 1.4),) * 2); ImageDraw.Draw(g).text((g.width / 2, g.height / 2), c, font=font, fill=255, anchor='mm')
                g = g.rotate(-90); s.im.paste(Image.new('RGB', g.size, fill), (int(x * K - g.width / 2), int((y + i * step) * K - g.height / 2)), g)
            else:
                s.d.text((x * K, (y + i * step) * K), c, font=font, fill=fill, anchor='mm')
    def rect(s, x0, y0, x1, y1, **k): s.d.rectangle((x0 * K, y0 * K, x1 * K, y1 * K), **{a: (b * K if a == 'width' else b) for a, b in k.items()})
    def rrect(s, x0, y0, x1, y1, r, **k): s.d.rounded_rectangle((x0 * K, y0 * K, x1 * K, y1 * K), r * K, **{a: (b * K if a == 'width' else b) for a, b in k.items()})
    def ell(s, x, y, rx, ry=None, **k): ry = ry or rx; s.d.ellipse(((x - rx) * K, (y - ry) * K, (x + rx) * K, (y + ry) * K), **{a: (int(b * K) if a == 'width' else b) for a, b in k.items()})
    def poly(s, pts, fill): s.d.polygon([(x * K, y * K) for x, y in pts], fill=fill)
    def line(s, pts, fill, w): s.d.line([(x * K, y * K) for x, y in pts], fill=fill, width=int(w * K), joint='curve')
    def grad(s, a, b, box=None, across=False):
        x0, y0, x1, y1 = box or (0, 0, s.w, s.h)
        w, h = (x1 - x0) * K, (y1 - y0) * K
        t = np.linspace(0, 1, w if across else h)[None, :, None] if across else np.linspace(0, 1, h)[:, None, None]
        px = np.broadcast_to(np.array(a) + (np.array(b) - np.array(a)) * t, (h, w, 3)).astype(np.uint8)
        s.im.paste(Image.fromarray(px), (x0 * K, y0 * K)); s.d = ImageDraw.Draw(s.im)
    def wear(s, amount=10, seed=0):
        r = np.random.default_rng(seed + len(s.name) * 7)
        a = np.asarray(s.im).astype(np.float32)
        low = np.asarray(Image.fromarray((r.random((max(2, s.h // 24), max(2, s.w // 24))) * 255).astype(np.uint8)).resize(s.im.size, Image.BICUBIC), np.float32) / 255
        a = a * (1 - amount / 100 * low[..., None]) + r.normal(0, amount * .35, a.shape[:2])[..., None]
        s.im = Image.fromarray(np.clip(a, 0, 255).astype(np.uint8)); s.d = ImageDraw.Draw(s.im)
    def done(s, wear=8):
        if wear: s.wear(wear)
        atlas.paste(s.im, (s.x * K, s.y * K))
        # Half a pixel inside, so neighbours never shine in. v points up.
        rects[s.name] = [(s.x + 1) / N, 1 - (s.y + s.h - 1) / N, (s.x + s.w - 1) / N, 1 - (s.y + 1) / N]

# ---- sixteen record sleeves
def sleeve(i, bg): return Card(f'sleeve{i}', (i % 8) * 256, (i // 8) * 256, 256, 256, bg)
rnd = random.Random(5)
c = sleeve(0, NAVY); c.grad((36, 10, 70), (255, 80, 130)); c.ell(128, 140, 74, fill=YELL)
for k in range(7): c.rect(40, 146 + k * 12, 216, 149 + k * 12 + k * .7, fill=(200 - k * 6, 56, 118))
c.text('NIGHT DRIVE', 128, 30, onest(24), CREAM, spacing=5); c.done()
c = sleeve(1, CREAM)
for k in range(9): c.ell(128, 128, 118 - k * 13, fill=[INK, CREAM][k % 2] if k != 4 else ORANGE)
c.done()
c = sleeve(2, INK)
for k in range(26):
    y0 = 60 + k * 6; pts = [(x, y0 - 26 * math.exp(-((x - 128) / 44) ** 2) * abs(math.sin(x * .19 + k * 1.7) * math.cos(x * .083 + k))) for x in range(34, 224, 3)]
    c.poly(pts + [(222, y0 + 8), (34, y0 + 8)], INK); c.line(pts, CYAN if k % 5 else PINK, 1.3)
c.done()
c = sleeve(3, HOT); c.rect(0, 128, 256, 256, fill=INK); c.ell(128, 128, 70, fill=INK); c.d.pieslice([58 * K, 58 * K, 198 * K, 198 * K], 0, 180, fill=HOT); c.text('音', 128, 124, dela(64), CREAM); c.done()
c = sleeve(4, (18, 90, 110)); 
for k in range(12): c.poly([(k * 24 - 30, 256), (k * 24 + 6, 256), (k * 24 + 90, 0), (k * 24 + 54, 0)], [(255, 180, 60), (240, 70, 90), (18, 90, 110)][k % 3])
c.rrect(24, 190, 150, 234, 22, fill=CREAM); c.text('FUNK 45', 87, 212, onest(24), INK); c.done()
c = sleeve(5, (230, 226, 218)); c.rect(20, 20, 236, 160, fill=VIOLET); c.ell(76, 100, 34, fill=PINK); c.ell(180, 90, 48, fill=CYAN); c.text('silent traffic', 20, 200, onest(28), INK, anchor='lm'); c.done()
c = sleeve(6, INK)
for k in range(150): c.ell(rnd.uniform(0, 256), rnd.uniform(0, 256), rnd.uniform(.5, 1.7), fill=CREAM)
c.ell(128, 132, 62, fill=(250, 90, 60)); c.d.ellipse([20 * K, 112 * K, 236 * K, 152 * K], outline=CREAM, width=5 * K); c.done()
c = sleeve(7, YELL)
for y in range(8):
    for x in range(8):
        if (x + y) % 2: c.rect(x * 32, y * 32, x * 32 + 32, y * 32 + 32, fill=INK)
c.ell(128, 128, 60, fill=HOT); c.done()
c = sleeve(8, (255, 170, 190)); c.poly([(128, 30), (222, 210), (34, 210)], (60, 30, 120)); c.ell(128, 150, 26, fill=(255, 170, 190)); c.ell(128, 150, 10, fill=INK); c.done()
c = sleeve(9, (12, 40, 46)); 
for k in range(10): c.d.arc([(20 + k * 11) * K, (60 + k * 11) * K, (236 - k * 11) * K, (276 - k * 11) * K], 180, 360, fill=MINT if k % 2 else YELL, width=5 * K)
c.text('GREEN ROOM', 128, 34, onest(22), CREAM, spacing=4); c.done()
c = sleeve(10, (240, 60, 70)); c.text('夜', 128, 122, dela(190), INK); c.done()
c = sleeve(11, CREAM); c.rect(0, 0, 128, 256, fill=(30, 60, 200)); c.ell(128, 128, 80, fill=(255, 90, 60)); c.d.pieslice([48 * K, 48 * K, 208 * K, 208 * K], 90, 270, fill=CREAM); c.done()
c = sleeve(12, (70, 20, 90))
for k in range(16): c.line([(x, 20 + k * 15 + 9 * math.sin(x * .045 + k * .55)) for x in range(0, 260, 4)], (255, 90 + k * 9, 200 - k * 8), 5)
c.done()
c = sleeve(13, (22, 22, 26)); c.rrect(40, 70, 216, 186, 10, fill=(232, 90, 60)); c.rrect(56, 84, 200, 150, 6, fill=CREAM); c.ell(92, 118, 18, fill=INK); c.ell(164, 118, 18, fill=INK); c.ell(92, 118, 7, fill=CREAM); c.ell(164, 118, 7, fill=CREAM); c.done()
c = sleeve(14, (150, 220, 230)); c.grad((255, 200, 210), (120, 190, 240)); c.poly([(0, 200), (70, 120), (120, 176), (180, 90), (256, 190), (256, 256), (0, 256)], (60, 60, 130)); c.ell(200, 60, 22, fill=CREAM); c.done()
c = sleeve(15, INK); c.text('808', 128, 128, dela(110), PINK); c.rect(20, 200, 236, 206, fill=CYAN); c.done()

# ---- six posters, 340 x 510
def poster(i, name, bg): return Card(name, i * 341, 514, 339, 508, bg)
c = poster(0, 'poster_live', INK); c.grad((60, 8, 90), (10, 8, 30)); c.ell(170, 190, 120, fill=HOT); c.poly([(196, 70), (120, 208), (166, 208), (138, 320), (228, 168), (178, 168)], YELL)
c.text('NIGHT CURRENT', 170, 362, onest(37), CREAM); c.text('電流の夜', 170, 412, dela(50), CYAN); c.text('LIVE HOUSE 88  23:00', 170, 466, onest(22), CREAM); c.done(14)
c = poster(1, 'poster_cat', CREAM); c.text('迷い猫', 170, 54, dela(74), (210, 30, 40)); c.rect(40, 104, 300, 322, fill=(236, 188, 90))
cx, cy = 170, 236
c.ell(cx, cy, 72, 62, fill=INK); c.poly([(cx - 70, cy - 8), (cx - 62, cy - 104), (cx - 12, cy - 54)], INK); c.poly([(cx + 70, cy - 8), (cx + 62, cy - 104), (cx + 12, cy - 54)], INK)
for sx in (-28, 28): c.ell(cx + sx, cy - 4, 15, 12, fill=(150, 240, 120)); c.ell(cx + sx, cy - 4, 4, 12, fill=INK)
c.poly([(cx - 6, cy + 20), (cx + 6, cy + 20), (cx, cy + 28)], (230, 120, 140))
c.text('クロ  オス  三歳', 170, 354, noto(28, 800), INK); c.text('音楽が好きです', 170, 392, noto(24, 500), INK)
for k in range(8): c.rect(k * 42 + 2, 430, k * 42 + 40, 508, fill=(255, 252, 240)); c.d.text(((k * 42 + 21) * K, 469 * K), '88', font=onest(17), fill=INK, anchor='mm')
c.done(12)
c = poster(2, 'poster_bath', (20, 34, 96)); c.grad((20, 34, 96), (230, 70, 160)); c.ell(170, 150, 84, fill=CREAM); c.ell(196, 138, 74, fill=(56, 42, 112)); c.text('月の湯', 170, 296, dela(84), CREAM)
for k in range(6): c.line([(x, 372 + k * 15 + 5 * math.sin(x * .06 + k)) for x in range(0, 342, 4)], CYAN, 3)
c.text('深夜二時まで', 170, 484, noto(28, 800), INK); c.done(14)
c = poster(3, 'poster_fm', (255, 200, 60)); c.ell(170, 176, 118, fill=INK)
for k in range(5): c.ell(170, 176, 104 - k * 20, outline=(255, 200, 60), width=3)
c.text('音町FM', 170, 350, dela(66), INK); c.text('88.8', 170, 432, dela(82), (220, 40, 60)); c.done(12)
c = poster(4, 'poster_ramen', (200, 24, 30)); c.ell(170, 330, 136, 36, fill=CREAM); c.d.pieslice([34 * K, 220 * K, 306 * K, 460 * K], 0, 180, fill=INK); c.ell(170, 334, 122, 26, fill=(226, 150, 50))
for k in range(5): c.line([(70 + k * 44 + 6 * math.sin(y * .1 + k), y) for y in range(210, 326, 4)], (252, 224, 150), 7)
c.ell(120, 334, 24, 11, fill=CREAM); c.ell(120, 334, 11, 6, fill=YELL); c.text('ラーメン', 170, 78, dela(70), CREAM); c.text('一杯 八百円', 170, 150, noto(36, 900), YELL); c.done(14)
c = poster(5, 'poster_wave', (12, 12, 20))
for k in range(30):
    y0 = 90 + k * 11; pts = [(x, y0 - 46 * math.exp(-((x - 170) / 58) ** 2) * abs(math.sin(x * .15 + k * 2.1) * math.cos(x * .061 + k * .7))) for x in range(44, 298, 3)]
    c.poly(pts + [(297, y0 + 14), (44, y0 + 14)], (12, 12, 20)); c.line(pts, (255, 80 + k * 5, 210), 1.8)
c.text('SILENT TRAFFIC', 170, 40, onest(31), CREAM); c.text('全国ツアー', 170, 466, noto(30, 900), CREAM); c.done(14)

# ---- machines, menus, small signs (row 1024..1536)
def machine(i, name, body, glow, title):
    c = Card(name, i * 260, 1026, 256, 508, body); c.rrect(12, 14, 244, 350, 6, fill=glow); c.rect(20, 22, 236, 74, fill=body); c.text(title, 128, 48, dela(33), CREAM)
    cols = [(230, 40, 60), (40, 120, 230), (250, 200, 60), (30, 170, 120), (240, 240, 240), (140, 60, 200), (250, 120, 40), (20, 30, 60)]
    for r in range(3):
        y = 88 + r * 86
        c.rect(20, y + 62, 236, y + 72, fill=(40, 44, 60))
        for k in range(6):
            x = 26 + k * 35; q = cols[(k * 3 + r * 5 + i) % 8]; c.rrect(x, y, x + 26, y + 60, 5, fill=q); c.rect(x, y + 18, x + 26, y + 38, fill=CREAM); c.ell(x + 13, y + 28, 7, fill=q); c.rect(x, y, x + 26, y + 5, fill=(190, 196, 206))
            c.rect(x + 3, y + 64, x + 23, y + 70, fill=(40, 200, 255) if r < 2 else (255, 70, 60))
    c.text('つめた〜い', 70, 338, noto(16, 800), (20, 110, 220)); c.text('あったか〜い', 186, 338, noto(16, 800), (220, 50, 40))
    c.rrect(170, 366, 240, 420, 4, fill=(24, 26, 34)); c.rect(180, 376, 230, 396, fill=(60, 255, 170)); c.text('130', 205, 386, onest(15), INK); c.ell(214, 408, 6, fill=(220, 40, 50)); c.rrect(20, 436, 160, 484, 5, fill=(20, 22, 30)); c.rect(178, 440, 236, 470, fill=(34, 36, 48)); c.done(6)
machine(0, 'machine_cyan', (26, 96, 150), (200, 250, 255), 'つめたい!'); machine(1, 'machine_red', (190, 30, 50), (255, 244, 230), 'SODA 88')
c = Card('menu', 520, 1026, 250, 250, (30, 22, 18)); c.rect(8, 8, 242, 242, outline=(180, 130, 70), width=4)
for k, (a, b) in enumerate((('醤油ラーメン', '八百円'), ('味噌ラーメン', '九百円'), ('焼き餃子', '五百円'), ('生ビール', '六百円'), ('半チャーハン', '四百円'))): c.d.text((22 * K, (38 + k * 43) * K), a, font=noto(23, 800), fill=CREAM, anchor='lm'); c.d.text((230 * K, (38 + k * 43) * K), b, font=noto(17, 600), fill=YELL, anchor='rm')
c.done(10)
c = Card('open', 520, 1280, 250, 80, (30, 8, 10)); c.text('営業中', 125, 40, dela(56), (255, 70, 60)); c.done(0)
c = Card('noren', 520, 1364, 500, 170, (28, 40, 110)); c.text('ら', 72, 86, dela(92), CREAM); c.text('あ', 190, 86, dela(92), CREAM); c.text('め', 310, 86, dela(92), CREAM); c.text('ん', 428, 86, dela(92), CREAM)
for x in (131, 250, 369): c.rect(x - 1, 20, x + 1, 170, fill=(8, 10, 30))
c.done(12)
c = Card('station', 774, 1026, 500, 150, CREAM); c.rect(0, 96, 500, 126, fill=HOT); c.text('音町', 250, 46, dela(58), INK); c.text('Otomachi', 250, 111, onest(24), CREAM); c.text('ネオン坂', 12, 140, noto(15, 700), INK, anchor='lm'); c.text('月の湯前', 488, 140, noto(15, 700), INK, anchor='rm'); c.poly([(18, 111), (34, 101), (34, 121)], CREAM); c.done(5)
c = Card('stickers', 774, 1180, 246, 180, (52, 54, 62))
for k in range(26):
    x, y = rnd.uniform(14, 232), rnd.uniform(14, 166); q = rnd.choice([PINK, CYAN, YELL, CREAM, HOT, MINT, ORANGE, INK]); t = rnd.choice(['88', '音', '猫', 'FM', 'NO', '夜', '?', 'OK', '雨', '♪'])
    (c.ell(x, y, 17, fill=q) if k % 3 else c.rrect(x - 24, y - 13, x + 24, y + 13, 4, fill=q)); c.text(t, x, y, noto(16, 900), INK if q != INK else CREAM)
c.done(20)
c = Card('price', 1024, 1180, 250, 116, YELL); c.text('中古盤 各種', 125, 34, noto(30, 900), INK); c.text('100円〜', 125, 82, dela(46), (210, 20, 40)); c.done(10)
c = Card('buy', 1024, 1300, 250, 116, (210, 20, 40)); c.text('レコード', 125, 34, noto(32, 900), CREAM); c.text('高価買取', 125, 80, dela(44), YELL); c.done(10)
c = Card('shutter_art', 1278, 1026, 506, 254, (96, 100, 116))
rn = np.random.default_rng(3)
for k in range(3): c.line([(20 + x * 8, 120 + 70 * math.sin(x * .16 + k * .5)) for x in range(60)], [HOT, CYAN, YELL][k], 26 - k * 7)
c.text('OTO', 250, 128, dela(150), INK, stroke=7, sfill=INK); c.text('OTO', 244, 122, dela(150), PINK, stroke=5, sfill=CREAM)
for k in range(12): x = rn.uniform(100, 420); c.line([(x, 176), (x, 176 + rn.uniform(14, 60))], PINK, 3)
c.done(16)
c = Card('label', 1788, 1026, 256, 254, (255, 74, 150)); c.ell(128, 127, 126, fill=(255, 74, 150)); c.ell(128, 127, 104, outline=CREAM, width=3); c.text('RESONA', 128, 70, onest(30), CREAM); c.text('音町録音', 128, 182, noto(24, 900), CREAM); c.ell(128, 127, 9, fill=INK); c.done(0)
c = Card('stop', 1278, 1284, 250, 250, (58, 58, 62)); c.tate('止まれ', 125, 48, dela(82), (226, 226, 220), 77); c.done(26)
c = Card('meter', 1532, 1284, 120, 120, (150, 154, 160)); c.ell(60, 52, 36, fill=(230, 232, 236)); c.text('0888', 60, 52, onest(20), INK); c.rect(20, 98, 100, 108, fill=(60, 64, 72)); c.done(10)
c = Card('keep', 1532, 1408, 252, 126, YELL)
for k in range(12): c.poly([(k * 44 - 40, 126), (k * 44 - 18, 126), (k * 44 + 24, 0), (k * 44 + 2, 0)], INK)
c.rect(0, 34, 252, 92, fill=YELL); c.text('頭上注意', 126, 63, noto(42, 900), INK); c.done(16)
c = Card('window_a', 1788, 1284, 126, 250, (255, 206, 140)); c.rect(0, 0, 126, 250, fill=(255, 206, 140)); c.poly([(0, 0), (40, 0), (22, 250), (0, 250)], (226, 150, 110)); c.poly([(126, 0), (92, 0), (106, 250), (126, 250)], (226, 150, 110)); c.ell(70, 70, 18, fill=(255, 236, 200)); c.rect(66, 0, 72, 54, fill=(150, 90, 60)); c.done(10)
c = Card('window_b', 1918, 1284, 126, 250, (150, 110, 255)); c.grad((240, 120, 255), (90, 60, 200))
for k in range(9): c.rect(0, k * 28, 126, k * 28 + 19, fill=(200 - k * 8, 120, 255))
c.done(8)

# ---- shop signs (row 1536..2048): horizontals 508 x 124, verticals 124 x 508
def wide(i, j, name, bg, t, font, fill, **k): c = Card(name, i * 512 + 2, 1538 + j * 128, 508, 124, bg); c.text(t, 254, 62, font, fill, **k); return c
wide(0, 0, 'sign_records', (30, 14, 40), '中古レコード 音町堂', dela(50), YELL).done(5)
wide(0, 1, 'sign_hotel', (18, 10, 60), 'ホテル 銀河', dela(74), PINK).done(3)
wide(0, 2, 'sign_cafe', (60, 26, 16), '純喫茶 ルナ', dela(72), (255, 220, 150)).done(5)
wide(0, 3, 'sign_game', (6, 40, 60), 'ゲームセンター', dela(60), CYAN).done(3)
def tall(i, name, bg, t, size, fill, step, top): c = Card(name, 514 + i * 128, 1538, 124, 508, bg); c.rect(5, 5, 119, 503, outline=fill, width=3); c.tate(t, 62, top, dela(size), fill, step); c.done(3)
tall(0, 'tall_ramen', (200, 20, 26), 'ラーメン', 84, CREAM, 116, 80); tall(1, 'tall_karaoke', (90, 10, 120), 'カラオケ', 84, YELL, 116, 80)
tall(2, 'tall_bath', (16, 40, 120), '月の湯', 96, CREAM, 150, 104); tall(3, 'tall_denki', (4, 60, 70), '電気街', 96, MINT, 150, 104)
tall(4, 'tall_mahjong', (250, 240, 220), '麻雀荘', 96, (20, 120, 60), 150, 104); tall(5, 'tall_hotel', (40, 8, 70), 'ホテル', 96, PINK, 150, 104)
c = Card('ad_moon', 1282, 1538, 380, 508, NAVY); c.grad((14, 10, 50), (250, 60, 160)); c.ell(190, 210, 128, fill=CREAM); c.grad((250, 60, 160), (255, 150, 90), (0, 330, 380, 508))
for k in range(9): c.rect(0, 336 + k * 20, 380, 338 + k * 20 + k, fill=(120, 20, 110))
c.text('夜は長い', 190, 214, dela(66), NAVY); c.text('LUNA SODA', 190, 452, dela(48), CREAM); c.done(2)
c = Card('ad_eye', 1666, 1538, 380, 508, (4, 40, 60)); c.grad((2, 30, 50), (0, 150, 170)); 
c.poly([(20 + x, 230 - 100 * math.sin(math.pi * x / 340)) for x in range(0, 341, 5)] + [(360 - x, 230 + 100 * math.sin(math.pi * x / 340)) for x in range(0, 341, 5)], CREAM); c.ell(190, 230, 84, fill=(250, 60, 160)); c.ell(190, 230, 42, fill=INK); c.ell(218, 200, 16, fill=CREAM)
c.text('見ている、', 190, 392, dela(50), CREAM); c.text('街も。', 190, 452, dela(50), CREAM); c.done(2)

img = atlas.resize((N, N), Image.LANCZOS)
img.save('out/print.webp', quality=82, method=6); img.save('tex/print.png')
json.dump(rects, open(T + '/print.json', 'w'), indent=0)
print(len(rects), 'pictures', os.path.getsize('out/print.webp') // 1024, 'kB')
