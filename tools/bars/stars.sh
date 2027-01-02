#!/bin/bash
# The rider, animals, trees and houses of the star story, cut out for the star bar.
cd "$(dirname "$0")/../.." || exit 1
raw=target/bars/stars
wishes() { for n in "$@"; do echo "h_$n|stars|.42|STARS=$n"; done; }
mapfile -t moving < <(wishes ride whale dragon crane)
mapfile -t still < <(wishes beasts trees town guests)
tools/bars/cut.sh $raw 1600x800 3 5.6 30 "${moving[@]}"
tools/bars/cut.sh $raw 1600x800 3 3.1 4 "${still[@]}"
python3 tools/bars/stars.py $raw "${OUT:-assets/bars/stars}"
