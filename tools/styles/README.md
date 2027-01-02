# Style files

The large files of the styles (models, places, sheets of cut-outs) are not part of the program. Resona
downloads them from the release [`styles`](https://github.com/Grinnazar/yt-music-fast/releases/tag/styles)
of this repository when somebody chooses a style for the first time.

| Pack | Style | Size |
| --- | --- | --- |
| `neon` | Neon, the full-screen story | 16.2 MB |
| `neon-bar` | Neon, the progress bar | 0.5 MB |
| `paper-bar` | Paper, the progress bar | 1.1 MB |
| `stars-bar` | Stars, the progress bar | 0.3 MB |

Pixel and Goth, and the stories of Paper and Stars, are drawn by code and need no download.

## Changing a file

1. Change it in `assets/neon` or `assets/bars`. A build from the source code reads the files there, without
   any download.
2. Run `python3 tools/styles/pack.py`. It writes the packs into `target/styles` and the list with their
   sizes and checksums into `assets/styles.json`, which is built into the program.
3. **Before** the next version of Resona is released, run `tools/styles/publish.sh`. It uploads the packs
   that are not on GitHub yet.

The name of a pack ends with a part of its checksum, so a changed pack is a new file and older versions of
the app keep finding theirs. Never delete packs from the release.

## On the computer of the user

The packs are kept in `~/.local/share/resona/styles` on Linux and in `%LOCALAPPDATA%\resona\resona\data\styles`
on Windows. At the start, Resona looks for missing files in the version it has replaced (up to 1.2.2 they
were inside the program) and in packs of older versions, and only downloads what it cannot find. Every file is
checked before it is used. `crates/ui-app/src/style_files.rs` does all of this.

To try the download without GitHub:

```bash
python3 -m http.server 8000 --bind 127.0.0.1 --directory target/styles &
RESONA_STYLES_URL=http://127.0.0.1:8000 cargo run --release
```
