"""The sheet of the paper bar, from the recordings `paper.sh` makes: paper.py <recordings> <sheet>"""

import sys
from multiprocessing import Pool

import numpy as np
from sheet import Sheet, nearest, pairs, parts, standing

RAW = sys.argv[1]
FINE = 2.4  # pixels of the sheet per point

# Things that stand around, from left to right, with their height in points. None is left out.
PLACES = {
    "p_village": [("home0", 26), ("home1", 27), ("home2", 34), ("home3", 40)],
    "p_side": [("yard0", 9), ("yard1", 8), ("yard2", 9), ("yard3", 10), ("yard4", 10.5), ("yard5", 16), ("yard6", 16), ("yard7", 18)],
    "p_forest": [("wood0", 33), None, ("wood1", 40), None, ("wood2", 24), None, ("wood3", 22)],
    "p_wood": [("moss0", 6.5), ("moss1", 7), ("moss2", 10), ("wood4", 32), ("wood5", 38)],
    "p_foot": [("moss3", 16), ("moss4", 10), ("moss5", 18), ("wood6", 30), None],
    "p_snow": [("snow0", 36), ("snow1", 42), ("snow2", 26), ("frost0", 20), ("frost1", 19), ("frost2", 21)],
    "p_cliff": [("snow3", 35), ("snow4", 26), ("frost3", 16), ("frost4", 14), None],
    "p_ice": [("frost5", 12), ("frost6", 18), ("frost7", 13), None, ("snow5", 33)],
    "p_burnt": [("fire0", 29), ("fire1", 22), ("fire2", 28), ("fire3", 31), ("fire4", 26), ("fire5", 40)],
    "p_battle": [("fire6", 33), None, ("fire7", 32), ("fire8", 38), ("fire9", 30), ("ash0", 18), ("ash1", 15)],
    "p_ash": [("ash2", 11), ("ash3", 12), ("ash4", 15), ("ash5", 14), ("goal", 47)],
}

# People are 18 points a metre; the recordings have 74.5 pixels a metre.
METRE = 74.5
SMALL = 18 * FINE / METRE
# Where a run repeats itself: length and first frame for every level.
LOOPS = [(31, 7), (32, 0), (33, 19), (34, 20)]


def things(name, wanted):
    sheet = Sheet()
    piece = pairs(f"{RAW}/{name}", [0])[0]
    ground = max(p[4] for p in parts(piece))
    found = standing(piece, ground)
    if len(found) != len(wanted):
        print(f"{name}: {len(found)} things instead of {len(wanted)}", [(round(f[0]), f[1]) for _, f in found])
    for want, (p, foot) in zip(wanted, found):
        if want:
            tall = foot[1] - np.flatnonzero((p[..., 3] > 0.3).any(1))[0]
            sheet.add(want[0], p, foot, want[1] * FINE / tall, FINE)
    return sheet.items


def row(recording):
    middle = next(iter(recording.values())).shape[1] / 2
    return [middle + (i - 1.5) * 4 * METRE for i in range(4)]


def run(who):
    sheet = Sheet()
    frames = [[first + round(i * length / 10) for i in range(10)] for length, first in LOOPS]
    recording = pairs(f"{RAW}/r_{who}", sorted({f for level in frames for f in level}))
    xs = row(recording)
    alone = {f: nearest(p, xs) for f, p in recording.items()}
    for level in range(4):
        # Everybody starts as the same poor fellow.
        if level > 0 or who == "knight":
            for i, f in enumerate(frames[level]):
                sheet.add(f"{who}{level}run{i}", alone[f][level], (xs[level], 598), SMALL, FINE)
    return sheet.items


def hit(who):
    sheet = Sheet()
    frames = [9, 10, 11, 12, 13, 15, 18]
    recording = pairs(f"{RAW}/s_{who}", frames)
    xs = row(recording)
    for i, f in enumerate(frames):
        for level, p in enumerate(nearest(recording[f], xs)):
            sheet.add(f"{who}{level}hit{i}", p, (xs[level], 598), SMALL, FINE)
    return sheet.items


def foes():
    sheet = Sheet()
    piece = pairs(f"{RAW}/f_foes", [0])[0]
    for i, (p, foot) in enumerate(standing(piece, max(p[4] for p in parts(piece)))):
        # This recording comes a little less close.
        sheet.add(f"foe{i}", p, foot, SMALL * 0.95 / 0.9, FINE)
    return sheet.items


def flight(folder, name, frames, wide, fine):
    """Something that flies away upwards, held in place."""
    sheet = Sheet()
    recording = pairs(f"{RAW}/{folder}", frames)
    rows = np.arange(recording[frames[0]].shape[0])
    rise = np.polyfit(frames, [float((p[..., 3].sum(1) * rows).sum() / p[..., 3].sum()) for p in recording.values()], 1)
    cols = np.flatnonzero((np.max([p[..., 3] for p in recording.values()], 0) > 0.3).any(0))
    scale = wide * fine / (cols[-1] - cols[0])
    for n, i in enumerate(frames):
        sheet.add(f"{name}{n}", recording[i], ((cols[0] + cols[-1]) / 2, np.polyval(rise, i)), scale, fine)
    return sheet.items


def work(job):
    return job[0](*job[1:])


if __name__ == "__main__":
    jobs = [(f, who) for f in (run, hit) for who in ("knight", "berserk", "fire")]
    jobs += [(foes,), (flight, "b_dragon", "dragon", list(range(14, 38, 3)), 84, 2.0), (flight, "b_crow", "crow", list(range(12, 28, 3)), 13, FINE)]
    jobs += [(things, *p) for p in PLACES.items()]
    sheet = Sheet()
    with Pool(8) as pool:
        for items in pool.map(work, jobs, chunksize=1):
            sheet.items += items
    sheet.save(sys.argv[2])
