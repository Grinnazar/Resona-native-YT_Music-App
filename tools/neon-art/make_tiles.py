"""Twelve tiling surfaces in one grey picture: columns = brightness, roughness, normal x, normal y; one row per surface."""
import sys
import numpy as np
from PIL import Image
S = 512
# name, contrast, mean brightness, mean roughness
LAYERS = [('painted_plaster_wall', 1.5, .62, .62), ('asphalt_02', 1.2, .52, .55), ('concrete_floor_worn_001', 1.4, .56, .6), ('dark_brick_wall', .8, .50, .62),
          ('long_white_tiles', 1.0, .66, .22), ('painted_metal_shutter', 1.0, .55, .38), ('metal_plate_02', 1.3, .52, .42), ('dark_wooden_planks', 1.2, .50, .52),
          ('square_concrete_pavers', 1.2, .54, .5), ('worn_plaster_wall', 1.0, .54, .62), ('rusty_painted_metal', 1.0, .55, .45), ('fabric_leather_02', 1.1, .5, .5)]
if sys.argv[1:] == ['names']: print(*[l[0] for l in LAYERS]); sys.exit()
load = lambda n, k: np.asarray(Image.open(f'tex/src/{n}-{k}.jpg').convert('RGB').resize((S, S), Image.LANCZOS), np.float32) / 255
rows = []
for name, contrast, mean, rough in LAYERS:
    d = load(name, 'diff') @ np.array([.3, .59, .11], np.float32)
    ao = load(name, 'ao')[..., 0]
    d = np.clip((d - d.mean()) * contrast + mean, .02, 1) * (.35 + .65 * ao)
    r = load(name, 'rough')[..., 0]
    r = np.clip((r - r.mean()) * 1.1 + rough, .04, 1)
    n = load(name, 'nor')
    print(name, d.mean().round(2), r.mean().round(2), n[..., :2].std((0, 1)).round(3))
    rows.append(np.concatenate([d, r, n[..., 0], n[..., 1]], 1))
img = Image.fromarray((np.concatenate(rows) * 255 + .5).astype(np.uint8))
img.save('out/tiles.webp', quality=80, method=6)
img.save('tex/tiles.png')
import os; print(img.size, os.path.getsize('out/tiles.webp') // 1024, 'kB')
