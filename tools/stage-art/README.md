# Stage art

Builds the people of the metal stage into one atlas with bones.

| Who | Where from |
| --- | --- |
| Singer | cut out of the painting `source/singer.png` by `singer.py`; `face.py` paints her mouth shapes, eyelids and brows |
| Guitarist | `kept/`; `guitarist.py` turns his painted hair into locks and gives him a second forearm for when the guitar goes up |
| Golem, dragon | `kept/`, unchanged |
| Drummer, five fans | drawn by `drummer.py` and `crowd.py` with the brushes of `paint.py` and the shared hands, boots and cuffs of `kit.py` |

```bash
pip install numpy opencv-python-headless skia-python pillow
python build.py                 # writes assets/stage/metal/{atlas.webp,rigs.bin,rigs.json}
python build.py --sheet out.png # also saves the packed atlas for a look
python singer.py singer.png     # one figure on its own
```

`cut.py` holds the tools for cutting paintings: masks, filling in what was hidden behind another part, and
`strip`, which straightens a curved lock of hair into a rectangle. In `rigs.json` such a lock is an entry of
`locks` (its strip in the atlas and the line it follows in the painting); the app hangs it on physics.
`wisps` are strips with a few loose strands.

Bone names are the contract with `crates/ui-app/src/stage`; moving a joint is fine, renaming one is not.
