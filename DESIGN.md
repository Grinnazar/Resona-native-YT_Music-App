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
| Playlist | The whole cover, and an upright cassette in its colours that looks out from behind it, like the record does. Nothing ever stands in front of a cover | The tape comes out and the reels turn |
| Artist | Round portrait in a slim dark record rim with fine grooves | The light on the rim turns and the photo comes closer |
| Liked songs | Pink sleeve with a heart, and an upright pink cassette behind it | The tape comes out and the reels turn |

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
  artist: "#FF6B57"       # coral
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

- **Sidebar** (`236px`, Tab hides it): five things and a lot of air between them, each with its own shape, so they never read as one list. Search is a field. The logo is a key: its record gets a push, the letters hop, and Home opens with fresh music. Home and Explore are rows with a sticker. **The one you are in is a tab in its own colour** (tangerine, lilac, sky for Search): the colour floods out of the sticker up to the page, and the page wears the same sticker. Two printed boxes: Liked songs and Playlists. Two flat keys for the song: Lyrics and Up next, with a count. At the bottom the power fader and Settings, and above them the update key when there is one. A tall window makes the gaps larger first, a low one still shows everything. What you set once is not here: account, installing, room colours, looking for updates. Playlists are never listed here, they have their own page.
- **Update key**: the more an update brings, the larger the key. A patch is a normal key, a minor version a tall one with a line of text, a major version a poster. All of them blink with a ring now and then (`anim::attention`), larger ones more often, and only while the window has the focus. In Saver they blink once.
- **Player**: song on the left, keys in the middle, lyrics, queue, output and volume on the right. The plain slider is the default; the animated bar gets its own row on top when it is switched on. The rest of the page ends above that row: nothing in it ever covers a list, a drawer or a message.
- **Home**: the first shelf is a poster with the other songs beside it, the rest are shelves with two keys to walk along them.
- **Explore**: moods as keys with a stripe of their own colour, one featured cover on a poster, then what the shuffle found.
- **Liked songs, playlist, artist**: a poster with the keys that matter, then the songs. Only rows on the screen are laid out, so a list of thousands costs the same as a short one.
- **Search**: field, filter, best match on a poster, results.
- **Lyrics**: the record beside words you can read from the other side of the room.
- **Full screen** starts without its large controls: the scene has the whole window, and one slim bar stays at the bottom: song, keys, progress, sound on or off, and the volume when there is room. The bar never hides by itself. Only the mouse pointer does, after `2.6s` of rest. On the plain wall the cover grows instead.
- **Full screen with controls** (`H`): the sleeve with its record, up to half the height of the window, with title and large keys. The stories (paper, neon, pixel, goth, stars) bring their own room; there the cover stays at `340px` and the record stays inside. The choice is remembered.
- **Style key** (top right of the full screen, `S`): opens all styles as pictures, right where one sees what they do. It is there whenever the mouse moves, and goes with the pointer.
- **Settings**: six tabs, two sides on a wide window. **Look** starts with one big knob for everything that costs power, then the styles.
- **First start**: one card that offers the sign-in and says what it is good for, with a way past it. Closing the sign-in window leads back to the card. It comes once; whoever already has settings or a sign-in never sees it.

### The power knob

| Mark | What it does |
| --- | --- |
| Saver (default) | Nothing moves, the plain slider, no style |
| Balanced | Everything on, except the style |
| Beautiful | Everything on |

The dots around the knob are a gauge: one of 17 is lit for Saver, half for Balanced, all for Beautiful.

Changing a single switch below turns it into "Your own mix", and the knob stands between the marks.

In the sidebar the same thing is a **fader**, like on a mixing desk: a groove that gets wider from Saver to Beautiful, because more of everything happens there. Drag it or click a name; with the keyboard, Enter goes on to the next mark. It is not a row of three keys: three keys say "one of these", a fader says "more or less".

### Style

One choice for the whole look of a playing song: what the full screen shows and, if the switch below is on, what the progress bar looks like. **Plain**, **Fits the song**, or one of the five stories for every song. Each is a tile with a picture, because names alone say nothing to somebody who has not seen them. A style that has to be downloaded first is dimmed and shows its size; the size moves into the picture when the name needs the room.

**3D scenes** has two decks of its own: the resolution (Auto, 540p to 1440p, Full; never more pixels than the window has) and the most pictures per second (Auto, 20, 30, 60). The pixel stories keep their big pixels at every resolution.

## 7. Motion

Things move because someone touched them, or because music plays. Nothing slides in for show.

- Pointer on a card: its carrier answers (see the table in Materials).
- While a song plays its record turns (`kit::record_turn`), at about 42 pictures per second, and only in the focused window.
- Keys sink in `50ms`, drawers slide in `220ms`, the wall changes colour in `400ms`.
- The printed boxes play under the pointer: the heart beats (two strokes) and lets small hearts go, the cassette dances on a spring and throws notes. While a song plays the reels turn slowly and the heart feels the bass, in frames that are drawn anyway. They ask for no frame of their own once they rest (`views/boxes.rs`).

**In the background nothing is drawn.** Every animation asks `anim::should_animate_playing_visual` or `anim::animations_enabled` first. New ones must do the same.

### The animated bars

A bar is a piece of its full-screen story, never a style of its own: the same figures, the same light, the same material. No story, no bar; those songs keep the plain slider.

- **The way is the progress.** Somebody from the story travels along it: the warrior, a car, the rider, the ship, the girl. They are the playhead, so there is no knob until the pointer is on the bar.
- **Behind them it is finished, ahead it is not yet.** What has been played is in full colour. What comes is folded, dark or only a line, but one can see where the song ends.
- **It tells a journey.** Four parts that look different at a glance, so one place in the song never looks like another.
- **The cut-outs come from the story** (`tools/bars`), not from a second drawing of the same thing.

### The star story

It is a print, not a painting: few flat inks per scene, everything drawn with thin lines, one warm light (`#FFE094`) that belongs to the star. Lines get thinner towards the ends, light only adds. New scenes come through the old one like ink through paper. Subjects stand left and right of the middle `516px`, because the cover and the keys are there when the controls are shown.

### The neon quarter

The place is the hero. Animals and people belong to it and mind their own business: nobody looks into the camera, nobody has a face one could get wrong. Whatever is alive has a simple shape and a real surface (fur, wet silk, wires of light).

- **Light comes from things.** Every lamp one sees lights what is near it, and nothing is lit by a lamp that is not there. Pink, cyan and violet belong to the signs, orange to lanterns and kitchens. Black stays black, and the ground is wet.
- **The music plays the lamps first**, then things that hang, swim or stand in water, then the camera, and that one only a little.
- **Every place needs four things**: a way in, something that listens to the music all the time, a big moment that lands on the loudest second, and something new to see after it. If the picture could be a photo for longer than five seconds, something is missing.
- **A change of place is a scene of its own.** Both places are alive while it happens. Never the same one twice in a row.

### The paper story

Rock and metal get a pop-up book. Everything is a sheet of paper with a thickness, a cut edge and a grain. There are no drawn outlines, no gradients that a printer could not make, and no faces beyond eyes and a beard.

- **Depth comes from layers.** Hills, houses, people and the frame are separate sheets with a gap between them. One large lamp from the upper left gives every gap its shadow. Glow belongs to fire, magic, lava, crystals and windows only.
- **Sharp, not cute.** Edges are zigzags, spikes and tears. People run, they do not stroll. A blow is one still picture in two colours, shorter than a tenth of a second.
- **One country, one scheme.** Each country is cut from its own few paper colours, never from those of the last two. The hero has a pale margin around him, like a sticker, so he is found at once in every scheme.
- **Nothing appears, everything unfolds.** What comes next stands up out of the road before he gets there. He is never moved to another place, and the camera never cuts.
- **Every event before the top makes him better.** One sees the thing fly to him, and sees it on him for the rest of the song.
- **At the end the frame closes around him**, wherever he has got to.
- **The look comes first.** On a slow computer the story shows fewer pictures, an even 45 per second, before anything gets blurry.

## 8. Checking a change

`resona --screenshot out.png --demo-view <page>` renders any page with sample data, without an account. Useful with it: `--demo-cover black|silver|amber`, `--demo-scale 1.5`, `--demo-size 960x620`, `--demo-progress paper`, `--demo-reactive`, `--demo-update 2.0.0` (the update key), `--demo-resolution 540p` (scenes, for recordings). Look at the page with the plain slider first, because that is what most people see.

Screenshots show the full-screen page on the plain wall, never with its scene. For the stories record a few seconds and look at the last picture: `resona --demo-record out-%03d.png --demo-audio song.wav --demo-from 10 --demo-to 13 --demo-fps 10 --demo-progress pixel --demo-view watch-idle`. The first second is the picture dissolving into view.

## 9. The icon

A tangerine key with a thick edge, a black record on it and a yellow play label: the rules 1 and 2 in one picture. The drawing is `assets/icons/resona.svg`; the PNG files and `resona.ico` are made from it.
