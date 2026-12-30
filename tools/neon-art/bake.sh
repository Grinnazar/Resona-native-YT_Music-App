#!/bin/bash
# bake.sh name [side samples]: builds a place (build_name.py), bakes its light and packs both for the app
set -e -o pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$NEON_WORK"
BUILD=1 "$NEON_TOOLS/bl.sh" --python-exit-code 3 --python "$NEON_TOOLS/bake_set.py" -- "$@"
python3 - "$1" <<'PY'
import sys, os, numpy as np
from PIL import Image
n = sys.argv[1]
Image.fromarray(np.load(f'tmp/{n}.light.npy')).save(f'out/{n}.light.webp', quality=88, method=4)
print('light', os.path.getsize(f'out/{n}.light.webp') // 1024, 'kB')
PY
