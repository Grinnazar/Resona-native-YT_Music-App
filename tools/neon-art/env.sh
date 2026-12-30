# Where things are. Source it before you start one of the Python scripts by hand.
export NEON_TOOLS="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" && pwd)"
# Everything that is made lands here, and is ignored by git.
export NEON_WORK="${NEON_WORK:-$(cd "$NEON_TOOLS/../.." && pwd)/target/neon-art}"
export BLENDER="${BLENDER:-blender}"
mkdir -p "$NEON_WORK"/{out,sets,tmp,tex/src,cast/out,cast/look}
