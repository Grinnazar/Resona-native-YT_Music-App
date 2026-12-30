#!/bin/bash
# cast.sh: builds all animals and neon signs and packs them for the app
set -e -o pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
bl() { "$NEON_TOOLS/bl.sh" --python-exit-code 3 "$@"; }
C="$NEON_TOOLS/cast" W="$NEON_WORK/cast"
bl --python "$C/build_cat.py"
bl "$W/cat_model.blend" --python "$C/cat_anim.py"
for n in whale manta jelly; do bl --python "$C/build_$n.py"; done
for n in cat whale manta jelly; do bl "$W/$n.blend" --python "$NEON_TOOLS/export_cast.py" -- "$NEON_WORK/out/$n.nm"; done
bl "$W/cat.blend" --python "$C/sign_cat.py"
python3 "$C/signs.py"
python3 "$NEON_TOOLS/pack_signs.py" "$W/out/signs.json" "$NEON_WORK/out/signs.nm"
