"""A plain beat of 24 seconds for the recordings: song.py <file.wav>"""

import sys
import wave

import numpy as np

RATE = 44100
t = np.arange(24 * RATE) / RATE
beat = t % 0.5
kick = np.sin(2 * np.pi * 55 * beat) * np.exp(-beat * 14)
tone = 0.25 * np.sin(2 * np.pi * 220 * t) * np.exp(-((t % 0.25) * 9))
sound = np.clip((kick + tone) * 0.6, -1, 1)
with wave.open(sys.argv[1], "wb") as f:
    f.setnchannels(2)
    f.setsampwidth(2)
    f.setframerate(RATE)
    f.writeframes((np.repeat(sound[:, None], 2, 1) * 32000).astype("<i2").tobytes())
