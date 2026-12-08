"""Writes the game's sound effects and music loops as 22 kHz mono WAV files.

Every sound is synthesised here, so the files can be regenerated and changed
without outside assets: python assets/sounds/generate.py
"""

import math
import random
import struct
import wave
from pathlib import Path

RATE = 22050
OUT = Path(__file__).parent


def write(name, samples):
    peak = max(1e-9, max(abs(s) for s in samples))
    scale = min(1.0, 0.9 / peak)
    with wave.open(str(OUT / f"{name}.wav"), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(b"".join(struct.pack("<h", int(s * scale * 32767)) for s in samples))


def square(phase):
    return 1.0 if phase % 1.0 < 0.5 else -1.0


def triangle(phase):
    p = phase % 1.0
    return 4 * p - 1 if p < 0.5 else 3 - 4 * p


def sweep(seconds, f0, f1, wave_fn=square, decay=6.0, volume=0.5):
    out, phase = [], 0.0
    n = int(seconds * RATE)
    for i in range(n):
        t = i / n
        phase += (f0 + (f1 - f0) * t) / RATE
        out.append(wave_fn(phase) * math.exp(-decay * t) * volume)
    return out


def noise(seconds, decay=8.0, volume=0.5, seed=1):
    rng = random.Random(seed)
    n = int(seconds * RATE)
    out, last = [], 0.0
    for i in range(n):
        last = 0.6 * last + 0.4 * rng.uniform(-1, 1)
        out.append(last * math.exp(-decay * i / n) * volume)
    return out


def mix(*tracks):
    n = max(len(t) for t in tracks)
    return [sum(t[i] for t in tracks if i < len(t)) for i in range(n)]


def effects():
    write("jump", sweep(0.18, 300, 700, decay=3))
    write("swing", noise(0.12, decay=5, volume=0.6, seed=2))
    write("hurt", mix(sweep(0.25, 400, 120, decay=4), noise(0.2, volume=0.3, seed=3)))
    write("coin", sweep(0.07, 988, 988, decay=1) + sweep(0.2, 1319, 1319, decay=5))
    write("defeat", mix(sweep(0.35, 500, 60, triangle, decay=3), noise(0.3, decay=6, volume=0.4, seed=4)))
    write("talk", sweep(0.05, 660, 700, decay=2, volume=0.3) + sweep(0.06, 880, 840, decay=3, volume=0.3))


def note(midi):
    return 440.0 * 2 ** ((midi - 69) / 12)


def loop(name, bpm, chords, lead, bass_wave=triangle, lead_wave=square):
    """Two bars per chord: a bass on the root, an arpeggio, and a lead line."""
    beat = 60.0 / bpm
    out = []
    for c, chord in enumerate(chords):
        for step in range(16):
            n = int(beat / 2 * RATE)
            root = note(chord[0] - 12)
            arp = note(chord[step % len(chord)] + 12)
            melody = lead[(c * 16 + step) % len(lead)]
            for i in range(n):
                t = i / RATE
                env = math.exp(-6 * i / n)
                s = 0.35 * bass_wave(root * t)
                s += 0.12 * square(arp * t) * env
                if melody:
                    s += 0.15 * lead_wave(note(melody) * t) * math.exp(-2 * i / n)
                out.append(s)
    write(name, out)


def music():
    # White Harbour: slow and calm, in C major.
    loop("harbour", 84, [[60, 64, 67], [57, 60, 64], [65, 69, 72], [67, 71, 74]],
         [72, 0, 0, 0, 76, 0, 74, 0, 72, 0, 0, 0, 67, 0, 0, 0], lead_wave=triangle)
    # Grass Field: bright and quick, in G major.
    loop("field", 120, [[67, 71, 74], [64, 67, 71], [60, 64, 67], [62, 66, 69]],
         [79, 0, 78, 0, 76, 0, 74, 0, 76, 0, 79, 0, 83, 0, 0, 0])
    # Ruins: low and uneasy, in A minor.
    loop("ruins", 96, [[57, 60, 64], [53, 57, 60], [55, 58, 62], [52, 56, 59]],
         [69, 0, 0, 72, 0, 0, 71, 0, 0, 0, 68, 0, 0, 0, 0, 0])


if __name__ == "__main__":
    effects()
    music()
