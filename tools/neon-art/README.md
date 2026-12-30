# Neon art

Builds everything in `assets/neon`: the places, things, animals, signs and prints of the neon quarter (`crates/ui-app/src/tale/neon`). Nothing is drawn by hand, so a change is a change of a number in one of these scripts.

You need [Blender](https://www.blender.org) 5.1, Python 3 with `numpy` and `Pillow`, and on Linux the fonts Noto Sans CJK and URW Gothic for the signs.

```bash
export BLENDER=/path/to/blender   # only if it is not in PATH
tools/neon-art/all.sh             # everything, takes a good while
tools/neon-art/bake.sh bath       # one place
tools/neon-art/bake.sh bath 256 16   # the same as a quick test: small and noisy light
tools/neon-art/cast.sh            # all animals and signs, half a minute
```

What is made lands in `target/neon-art` (or in `$NEON_WORK`). Look at it, then copy `target/neon-art/out/*` to `assets/neon`.

| Script | What it does |
| --- | --- |
| `kit.py` | Building blocks for places: boxes with worn edges, tubes, lathes, letters, pipes, wires |
| `build_*.py` | One place each |
| `bake_set.py` | Cycles bakes the light of a place, one picture per group of lamps, and packs it |
| `props.py`, `prop.py` | Swallow, loudspeaker, umbrella walker, cars, drone, strap, can |
| `make_print.py` | One sheet with all posters, signs and record sleeves |
| `make_tiles.py`, `fetch_textures.py` | Twelve surfaces in one picture, from [Poly Haven](https://polyhaven.com) (CC0) |
| `cast/build_*.py`, `cast/cat_*.py` | Cat, whale, manta, jellyfish: shape, bones, movements |
| `cast/signs.py`, `pack_signs.py` | Neon figures as bent glass, several poses each |
| `export_cast.py`, `nm.py` | The file format the app reads |
| `preview.py`, `look_props.py` | A quick picture of a place or a thing |

## Rules

- Metres, z points up. Places look towards -y, the animals too.
- **Eight groups of lamps per place.** Their light is baked apart, and the app mixes it with the music. Group 7 is always the sky. A lamp can also have a number (`aux`), then the app can move it alone, for example as a bar of an equaliser.
- The street has a third layer of light: the morning sun at three heights (`x_sun*` only throw shadows then).
- Objects that start with `x_` give light or shadow, but are not in the app.
- In `props.py` an object called `leg.L.boot` hangs on the joint `leg.L`. A test checks that every joint the app moves has points.
- Every corner is 32 bytes, see `nm.py` and `model.rs`. `cargo test -p ui-app neon` reads all files and complains about broken ones.
- The cat has fur in shells: paint decides how long it is, and in which direction it is combed.
