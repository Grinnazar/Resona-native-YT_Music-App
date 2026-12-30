#!/bin/bash
# all.sh: makes everything in assets/neon again. Takes a good while, most of it for the light.
set -e
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$NEON_WORK"
(cd tex/src && python3 "$NEON_TOOLS/fetch_textures.py" $(python3 "$NEON_TOOLS/make_tiles.py" names))
python3 "$NEON_TOOLS/make_tiles.py"
python3 "$NEON_TOOLS/make_print.py"
for n in street bath train wall crossing canyon; do "$NEON_TOOLS/bake.sh" $n; done
"$NEON_TOOLS/bl.sh" --python-exit-code 3 --python "$NEON_TOOLS/prop.py" -- "$NEON_TOOLS/props.py"
"$NEON_TOOLS/cast.sh"
echo "Look at $NEON_WORK/out, then copy it to assets/neon."
