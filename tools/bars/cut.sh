#!/bin/bash
# cut.sh <folder> <size> <from> <to> <pictures per second> "name|story|seed|SETTING=value ..." ...
# Records every wish twice with the workbench of its story, in front of black and in front of white.
# From such a pair `sheet.py` gets the thing itself, with clean edges. Nothing shows up on your screen.
cd "$(dirname "$0")/../.." || exit 1
mkdir -p "$1"; out=$(cd "$1" && pwd) size=$2 from=$3 to=$4 fps=$5; shift 5
bin=$PWD/target/bench/release/resona
song=$out/song.wav
[ -f "$song" ] || python3 tools/bars/song.py "$song"

one() {
  IFS='|' read -r name story seed settings <<<"$1"
  local to_dir="$out/$name-$2" screen="resona-cut-$$-$name-$2"
  mkdir -p "$to_dir/.config"
  export screen
  # shellcheck disable=SC2086
  env $settings SAGA_BARE="$2" STARS_BARE="$2" XDG_CONFIG_HOME="$to_dir/.config" dbus-run-session -- bash -c '
    mutter --headless --wayland --no-x11 --virtual-monitor "$0" --wayland-display "$screen" >/dev/null 2>&1 &
    for i in $(seq 50); do [ -S "$XDG_RUNTIME_DIR/$screen" ] && break; sleep 0.1; done
    WAYLAND_DISPLAY="$screen" DISPLAY= timeout 100 "$@"
    kill $!' "$size" \
    "$bin" --demo-record "$to_dir/p-%03d.png" --demo-audio "$song" --demo-view watch-idle --demo-progress "$story" \
    --demo-size "$size" --demo-resolution full --demo-from "$from" --demo-to "$to" --demo-fps "$fps" --demo-seed "$seed" \
    >"$to_dir/log.txt" 2>&1 || echo "$name-$2 failed, see $to_dir/log.txt"
}

running=0
for wish in "$@"; do for behind in 0 1; do
  one "$wish" $behind &
  running=$((running + 1))
  [ $((running % ${JOBS:-6})) = 0 ] && wait
done; done
wait
