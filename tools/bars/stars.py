"""The sheet of the star bar, from the recordings `stars.sh` makes: stars.py <recordings> <sheet>"""

import sys
from multiprocessing import Pool

import numpy as np
from sheet import Sheet, loop, only, pairs, parts

RAW = sys.argv[1]
FINE = 2.4  # pixels of the sheet per point


def moving(folder, name, count, wide, least, most, fine=FINE):
    """Something that moves on the spot, `count` pictures of one round."""
    sheet = Sheet()
    recording = pairs(f"{RAW}/h_{folder}")
    length, first = loop(recording, least, most)
    print(folder, "repeats after", length, "frames from", first)
    frames = [recording[first + round(i * length / count)] for i in range(count)]
    seen = np.max([p[..., 3] for p in frames], 0) > 0.3
    cols, rows = np.flatnonzero(seen.any(0)), np.flatnonzero(seen.any(1))
    foot = ((cols[0] + cols[-1]) / 2, rows[-1] + 1 if folder == "ride" else (rows[0] + rows[-1]) / 2)
    for i, p in enumerate(frames):
        sheet.add(f"{name}{i}", p, foot, wide * fine / (cols[-1] - cols[0]), fine)
    return sheet.items


def shelf(folder, rows):
    """Things in rows one above the other; every row: name, height in points, from and to in the picture."""
    sheet = Sheet()
    piece = pairs(f"{RAW}/h_{folder}", [0])[0]
    high = piece.shape[0]
    for name, tall, a, b, count in rows:
        band = piece.copy()
        band[: int(a * high)] = 0
        band[int(b * high) :] = 0
        # Every thing stands in the middle of its own field.
        field = band.shape[1] / count
        for i in range(count):
            one = band.copy()
            one[:, : int(i * field)] = 0
            one[:, int((i + 1) * field) :] = 0
            big = max(parts(one, 20), key=lambda p: (p[3] - p[1]) * (p[4] - p[2]))
            foot = ((big[1] + big[3]) / 2, big[4])
            sheet.add(f"{name}{i}", one, foot, tall * FINE / (big[4] - big[2]), FINE)
    return sheet.items


def beasts():
    sheet = Sheet()
    piece = pairs(f"{RAW}/h_beasts", [0])[0]
    big = [p for p in parts(piece, 2000)]
    for (mask, a, top, b, bottom), name, tall in zip(big, ["deer0", "fox0"], [30, 15]):
        sheet.add(name, only(piece, mask), ((a + b) / 2, bottom), tall * FINE / (bottom - top), FINE)
    return sheet.items


def work(job):
    return job[0](*job[1:])


if __name__ == "__main__":
    jobs = [
        (moving, "ride", "ride", 10, 54, 15, 60),
        (moving, "whale", "whale", 8, 62, 30, 50),
        (moving, "dragon", "wyrm", 8, 96, 30, 50, 2.0),
        (moving, "crane", "crane", 6, 17, 10, 40),
        (shelf, "trees", [("snow", 27, 0.0, 0.34, 6), ("dome", 27, 0.34, 0.65, 6), ("thorn", 25, 0.66, 1.0, 4)]),
        (shelf, "town", [("house", 17, 0.0, 0.34, 8), ("cloud", 13, 0.34, 0.65, 4), ("puff", 13, 0.66, 1.0, 4)]),
        (shelf, "guests", [("balloon", 24, 0.0, 0.52, 3), ("giant", 40, 0.52, 1.0, 3)]),
        (beasts,),
    ]
    sheet = Sheet()
    with Pool(8) as pool:
        for items in pool.map(work, jobs, chunksize=1):
            sheet.items += items
    sheet.save(sys.argv[2])
