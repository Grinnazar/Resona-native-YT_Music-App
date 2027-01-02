# Pictures for the progress bars

Paper, stars and neon are made of cut-outs from their own full-screen story, so a bar always looks like
a piece of it. These scripts make the sheets in `assets/bars` (`<name>.webp` with the pictures,
`<name>.txt` with the place, size and foot of each). The pixel and goth bars need no files, their art is
in the code.

| Sheet | Made by | From |
|---|---|---|
| `paper` | `paper.sh`, `paper.py` | recordings of the paper story |
| `stars` | `stars.sh`, `stars.py` | recordings of the star story |
| `neon` | `neon.sh`, `neon_town.py`, `neon_cast.py`, `neon.py` | Blender, with the kit and models of `tools/neon-art` |

`cut.sh` records one thing twice, in front of black and in front of white. `sheet.py` works out the
clean cut-out from the two pictures and packs the sheet.

## Making them again

Needs Python with Pillow and numpy; for the recordings `mutter`, `dbus-run-session` and a build with the
workbench; for neon also Blender 5 and an RTX card, and once `tools/neon-art/all.sh`.

```bash
cargo build --release -p ui-app --features workbench --target-dir target/bench
tools/bars/paper.sh     # about 2 minutes
tools/bars/stars.sh     # about 1 minute
tools/bars/neon.sh      # about 2 minutes
cargo test -p ui-app sheet
```

Everything in between lands in `target/bars`. The recordings depend on the stories: after a change there,
look at the sheet, because `paper.py` and `stars.py` name things by their order from left to right. They
say so when a different number of things turns up.
