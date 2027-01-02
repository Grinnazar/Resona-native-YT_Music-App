#!/bin/bash
# Things and people of the paper story, cut out for the paper bar.
cd "$(dirname "$0")/../.." || exit 1
raw=target/bars/paper
wide() { tools/bars/cut.sh $raw 1600x800 "$@"; }
# name, country (site/season/colours/slope), zoom, rim of light, seed, things
row() { echo "$1|paper|$5|SAGA=country:$2;item:$6 SAGA_ZOOM=$3 SAGA_RIM=$4"; }
all() { local out=; for n in $2; do out+=",${1/N/$n}"; done; echo "${out:1}"; }

wide 3 3.1 4 \
  "$(row p_village Village/Autumn/Rust/0 .42 .10 .003 "$(all near.Village.N.Autumn '0 1 2 3')")" \
  "$(row p_side Village/Autumn/Rust/0 .42 .09 .003 "$(all side.Village.N.Autumn '0 1 2 3 4'),signpost,tent,wagon")" \
  "$(row p_forest Forest/Summer/Moss/0 .42 .12 .007 Forest-Summer-near-2,stump,Forest-Summer-near-3,stump,Forest-Summer-near-4,stump,Forest-Summer-near-5)" \
  "$(row p_wood Forest/Summer/Moss/0 .42 .12 .007 log,stump,campfire,hut,tree)" \
  "$(row p_foot Foothills/Autumn/Wild/0 .42 .10 .006 "$(all Foothills-Autumn-near-N '0 1 2 3 4 5')")" \
  "$(row p_snow Snow/Winter/Frost/0 .42 .10 .004 "$(all Snow-Winter-near-N '0 1 2 3 4 5')")" \
  "$(row p_cliff Cliffs/Winter/Frost/0 .42 .10 .004 "$(all Cliffs-Winter-near-N '0 1 2 3 4 5')")" \
  "$(row p_ice Snow/Winter/Frost/0 .42 .10 .004 icespikes,frozen,crystals,temple,oldtree)" \
  "$(row p_burnt Burnt/Autumn/Ember/0 .42 .035 .000 "$(all near.Burnt.N.Autumn '0 1 2 3 4 5')")" \
  "$(row p_battle Battlefield/Autumn/Blood/0 .42 .035 .001 "near.Battlefield.0.Autumn,stump,$(all near.Battlefield.N.Autumn '1 2 3 4 5')")" \
  "$(row p_ash Ash/Autumn/Ember/0 .42 .035 .000 rockspikes,crystals,brazier,remains,temple)" \
  "f_foes|paper|.003|SAGA=country:Village/Autumn/Rust/0;person:Skeleton,BoneKnight,Cultist,Bandit,Rival/Guard SAGA_GAP=3.6 SAGA_ZOOM=.9 SAGA_RIM=.045"

# name, class, act
team() { echo "$1|paper|.003|SAGA=country:Village/Autumn/Rust/0;person:$(all "$2N" '0 1 2 3')/$3 SAGA_GAP=4 SAGA_ZOOM=.95 SAGA_RIM=.05"; }
wide 3 3.9 60 "$(team r_knight Knight RunArmed)" "$(team r_berserk Berserker RunArmed)" "$(team r_fire Fire RunArmed)"
wide 3.9 5.1 30 "$(team s_knight Knight Over)" "$(team s_berserk Berserker Spin)" "$(team s_fire Fire Cast)"

tools/bars/cut.sh $raw 1600x1000 12.2 13.6 30 \
  "b_dragon|paper|.003|SAGA=beast:Dragon SAGA_ZOOM=.5" "b_crow|paper|.003|SAGA=beast:Crow SAGA_ZOOM=1.5"

python3 tools/bars/paper.py $raw "${OUT:-assets/bars/paper}"
