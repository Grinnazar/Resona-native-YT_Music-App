---
name: "Resona — Record Shop"
description: "A gig poster on the wall of a record shop. The walls take the colour of the record that plays, covers are sleeves with a record inside, and everything with a thick edge can be pressed."
---

# Resona — Design System ("Record Shop")

This file says what the app looks like and why. The code for it is in `crates/ui-app/src/kit.rs` (materials, keys, records, stickers), `media.rs` (what a song, an album, a playlist and an artist look like), `theme.rs` (colours, power presets) and `views/mod.rs` (posters, cards, rows, shelves).

## 1. The idea

You walk into a small record shop. Posters hang on painted walls, sleeves stand on shelves, and there is a counter with a player on it.

Four rules follow from that. When something new does not fit them, change the new thing, not the rules.

1. **A thick edge means you can press it.** Keys have a darker edge underneath and sink when pressed. A key that is switched on stays down. Information has no edge and lies flat.
2. **Yellow means play.** Play keys, the song that plays, the line that is being sung. Nothing else is yellow, except word stickers. On grey rooms (Blackout, Graphite) yellow turns to cream.
3. **The colour of the record means "this one".** Progress, volume, the open tab, a switch that is on.
4. **Every place has one sticker colour**, and it never changes with the room. That is how people find their way without reading.

Boldness is spent in one place: the poster at the top of a page. Rows, settings and menus stay quiet.

## 2. Materials

| Material | Where | How it is made |
| --- | --- | --- |
| Painted wall | Behind every page | One colour, paper grain, halftone dots that fade out from the top right corner |
| Poster | Top of a page | Cut like a sleeve (`4px`), print in the colour of the cover, halftone from the bottom right |
| Sleeve | Every cover | Corner radius `4px`, one shadow, light on its edges |
| Record | Behind songs, on empty pages, in the colour picker | Grooves, two bands of light, a label in the colour of the cover |
| Printed box | Liked songs and Playlists in the sidebar | Sticker colour, halftone, a picture of what is inside, thick edge |
| Counter | Player at the bottom | Lighter than the wall, a light front edge |
| Sheet | Groups in Settings | A little lighter than the wall, grain, flat |
| Raised paper | Menus, drawers, dialogs | One soft shadow, grain, no outline |
| Tray | Text fields, sliders | Darker than its surroundings |

There are no glows, no glass, no metal and no outlines around boxes. The only outline is the focus ring for the keyboard.

Grain and halftone are drawn once and kept, so they cost nothing per frame.

### What a thing is, you see before you read

Every kind of music comes on its own carrier. The shape says what a click will open, the words below only say its name.

| Kind | Carrier | When the pointer comes |
| --- | --- | --- |
| Song | Sleeve with a black record behind it | The record comes out |
| Album, single or EP as a list | CD case with a dark spine and a rainbow disc | The disc comes out |
| Playlist | Cover with a cassette leaning on it, in the colours of the cover | The reels turn |
| Artist | Cream backstage pass with photo and name, on a coral strap and a pin | The pass swings like a pendulum |
| Liked songs | Pink sleeve with a heart, and a pink cassette | The reels turn |

The poster at the top of a page shows the same carrier as the card that led there. A new kind of thing needs a new carrier with its own outline: if two kinds look the same in black and white, one of them is wrong.

## 3. Colour

The room is computed from the cover (`AlbumPalette`). Every hue gets the **same brightness** for the same role, so a yellow room is as calm as a blue one and the text has the same contrast in all of them. The tests in `theme.rs` check this for the whole colour circle: main text at least 7:1, secondary text 5.5:1, muted text 4.5:1.

```yaml
print:
  cream: "#FFF8EC"        # all text; secondary is 76 % of it, muted 59 %
  ink: "#1C1410"          # print on stickers and light keys
stickers:                 # fixed, one per place
  home: "#FF9A4D"         # tangerine
  explore: "#C3A9FF"      # lilac
  search: "#6CCBFF"       # sky
  liked: "#FF7CA3"        # pink, also every thumbs up that is on
  playlists: "#6FDDA4"    # mint
  artist: "#FF6B57"       # coral, the strap of the backstage pass
  lyrics: "#F4E26B"       # lemon
  queue: "#FFF1DC"        # cream
  settings: "#C9D3DC"     # slate
semantic:
  warning: "#FFC24A"
  danger: "#FF8A80"
```

Rooms to choose from: **Match the cover**, Blackout (real black for OLED), Graphite, Cherry, Blueberry, Mint, Honey, Grape, Bubblegum, Lagoon.

## 4. Type

- **Dela Gothic One** for names of pages, songs on a poster and the line being sung. Never for running text, never smaller than `18px`.
- **Onest** for everything else, in two real weights (regular and bold).

Both are shipped in `assets/fonts` under the SIL Open Font License. Letters they do not have (Japanese, Korean and so on) come from the system.

```yaml
type:
  poster-name: { font: Dela Gothic One, size: 46px, middle: 36px, small: 22-29px }
  page-name:   { font: Dela Gothic One, size: 28px }
  lyric-now:   { font: Dela Gothic One, size: 31px, drawer: 21px }
  section:     { font: Onest Bold, size: 19px }
  card-title:  { font: Onest Bold, size: 14.5px }
  body:        { font: Onest, size: 14-15px }
  detail:      { font: Onest, size: 13-13.5px }
```

Lines stay under 80 letters. A name that needs two rows breaks before its bracket (`kit::layout_title`), so no single word is left over.

## 5. Words

- Sentence case everywhere. No all caps, no labels above headings.
- Say what happens: "Keep playing when the window closes", not "Close to tray".
- Facts are joined with commas (`views::plain_facts`), not with dots or dashes.
- An empty page says what to do next. An error says what broke and shows the key that fixes it.
- One name for one thing: the drawer, the key and the shortcut are all called "Up next".

## 6. Pages

- **Sidebar** (`236px`, Tab hides it): four groups, and each has its own shape, so they never read as one list. Search is a field. Home and Explore are rows with a sticker. **Your music** is two printed boxes: Liked songs and Playlists. **This song** is two flat keys: Lyrics and Up next, with a count. Below them: account, Settings, the paint roller for the room colour, updates. Playlists are never listed here, they have their own page.
- **Player**: song on the left, keys in the middle, lyrics, queue, output and volume on the right. The plain slider is the default; the animated bar gets its own row on top when it is switched on. The rest of the page ends above that row: flames, waves and stars never cover a list, a drawer or a message.
- **Home**: the first shelf is a poster with the other songs beside it, the rest are shelves with two keys to walk along them.
- **Explore**: moods as keys with a stripe of their own colour, one featured cover on a poster, then what the shuffle found.
- **Liked songs, playlist, artist**: a poster with the keys that matter, then the songs. Only rows on the screen are laid out, so a list of thousands costs the same as a short one.
- **Search**: field, filter, best match on a poster, results.
- **Lyrics**: the record beside words you can read from the other side of the room.
- **Full screen**: the sleeve with its record on the plain wall, up to half the height of the window. The Metal Stage and the stories (neon, pixel, goth, stars) bring their own room; there the cover stays at `340px` and the record stays inside.
- **Full screen without controls** (`H` or "Hide controls"): the scene gets the whole window. Cover, title and keys go away, one slim bar comes up from the bottom when the pointer moves, for a moment when a new song starts, and stays while the music is paused. It leaves after `2.6s`, and the pointer with it. On the plain wall the cover grows instead. The choice is remembered.
- **Settings**: six tabs, two sides on a wide window. **Look** starts with one big knob for everything that costs power.

### The power knob

| Mark | What it does |
| --- | --- |
| Saver (default) | Nothing moves, the plain slider, no scenes |
| Balanced | Records turn, full-screen covers get their shows, the rest is quiet |
| Beautiful | Everything on: animated bar, music-reactive walls, sharp covers |

The dots around the knob are a gauge: one of 17 is lit for Saver, half for Balanced, all for Beautiful.

Changing a single switch below turns it into "Your own mix".

## 7. Motion

Things move because someone touched them, or because music plays. Nothing slides in for show.

- Pointer on a card: its carrier answers (see the table in Materials). A pass is pushed by the speed of the pointer and hangs still again after a few swings.
- While a song plays its record turns (`kit::record_turn`), at about 42 pictures per second, and only in the focused window.
- Keys sink in `50ms`, drawers slide in `220ms`, the wall changes colour in `400ms`.

**In the background nothing is drawn.** Every animation asks `anim::should_animate_playing_visual` or `anim::animations_enabled` first. New ones must do the same.

### The star story

It is a print, not a painting: few flat inks per scene, everything drawn with thin lines, one warm light (`#FFE094`) that belongs to the star. Lines get thinner towards the ends, light only adds. New scenes come through the old one like ink through paper. Subjects stand left and right of the middle `516px`, because the cover and the keys are there when the controls are shown.

### The neon quarter

The place is the hero. Animals and people belong to it and mind their own business: nobody looks into the camera, nobody has a face one could get wrong. Whatever is alive has a simple shape and a real surface (fur, wet silk, wires of light).

- **Light comes from things.** Every lamp one sees lights what is near it, and nothing is lit by a lamp that is not there. Pink, cyan and violet belong to the signs, orange to lanterns and kitchens. Black stays black, and the ground is wet.
- **The music plays the lamps first**, then things that hang, swim or stand in water, then the camera, and that one only a little.
- **Every place needs four things**: a way in, something that listens to the music all the time, a big moment that lands on the loudest second, and something new to see after it. If the picture could be a photo for longer than five seconds, something is missing.
- **A change of place is a scene of its own.** Both places are alive while it happens. Never the same one twice in a row.

## 8. Checking a change

`resona --screenshot out.png --demo-view <page>` renders any page with sample data, without an account. Useful with it: `--demo-cover black|silver|amber`, `--demo-scale 1.5`, `--demo-size 960x620`, `--demo-progress lava`, `--demo-reactive`. Look at the page with the plain slider first, because that is what most people see.

Screenshots show the full-screen page on the plain wall, never with its scene. For the Metal Stage and the stories record a few seconds and look at the last picture: `resona --demo-record out-%03d.png --demo-audio song.wav --demo-from 10 --demo-to 13 --demo-fps 10 --demo-progress pixel --demo-view watch-idle`. The first second is the picture dissolving into view.

## 9. The icon

A tangerine key with a thick edge, a black record on it and a yellow play label: the rules 1 and 2 in one picture. The drawing is `assets/icons/resona.svg`; the PNG files and `resona.ico` are made from it.
