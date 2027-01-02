#!/bin/bash
# Houses, cars, people and sea animals of the neon story, cut out for the neon bar. The story's own art
# has to be made first, see `tools/neon-art`.
cd "$(dirname "$0")/../.." || exit 1
source tools/neon-art/env.sh
out=$PWD/target/bars/neon
mkdir -p "$out"
tools/neon-art/bl.sh --python tools/bars/neon_town.py -- "$out" || exit 1
tools/neon-art/bl.sh --python tools/bars/neon_cast.py -- "$out" || exit 1
python3 tools/bars/neon.py "$out" "$NEON_WORK/cast/out/signs.json" assets/bars/neon
