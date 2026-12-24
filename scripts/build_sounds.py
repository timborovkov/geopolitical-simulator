"""Build the game's sound files from public-domain recordings and small syntheses.

    python3 scripts/build_sounds.py --sources DIR [--only NAME ...] [--jobs N]
    python3 scripts/build_sounds.py --validate
    python3 scripts/build_sounds.py --check
    python3 scripts/build_sounds.py --preview DIR

The first form reads the recordings from DIR, fetching the missing ones, and writes the sound
files and their manifest. DIR must be outside the repository. The recordings are instrument notes
from two libraries released under CC0 1.0, read at pinned commits. Paper, pens, crowds and rumble
are synthesised here. Every random choice is seeded, so one machine always gives the same files;
another may differ in the last bit of a sample where its maths library rounds differently.
"""
from __future__ import annotations

import argparse
import array
import bisect
import hashlib
import json
import math
import operator
import random
import struct
import sys
import urllib.parse
import urllib.request
import wave
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "crates/desktop/assets/sounds"
RATE = 44100
LIBRARIES = {
    "vcsl": {
        "title": "Versilian Community Sample Library",
        "creator": "Versilian Studios LLC and contributors",
        "repository": "sgossner/VCSL",
        "commit": "c1ea7bcc3c7309650ab0da9d15c9cd1fbc4a4c7e",
        "license_file": "LICENSE",
    },
    "vsco": {
        "title": "VS Chamber Orchestra: Community Edition",
        "creator": "Recorded by Sam Gossner and Simon Dalzell, cut by Elan Hickler",
        "repository": "sgossner/VSCO-2-CE",
        "commit": "440300901dfe9275fd84e0b7763af1f8443ae62e",
        "license_file": "LICENSE",
    },
}
IDIO = "vcsl:Idiophones/Struck Idiophones/"
DRUM = "vcsl:Membranophones/Struck Membranophones/"
SOURCES = Path()
USED: set[str] = set()


# --- Reading and writing ---------------------------------------------------------------------
def url_of(name):
    library, path = name.split(":", 1)
    entry = LIBRARIES[library]
    return (f"https://raw.githubusercontent.com/{entry['repository']}/{entry['commit']}/"
            + urllib.parse.quote(path))


def source_file(name):
    library, path = name.split(":", 1)
    target = SOURCES / library / path
    if not target.exists():
        target.parent.mkdir(parents=True, exist_ok=True)
        with urllib.request.urlopen(url_of(name), timeout=120) as reply:
            target.write_bytes(reply.read(64 << 20))
    USED.add(name)
    return target


def read_wav(path):
    """Left and right channels as floats, and the sample rate."""
    data = path.read_bytes()
    if data[:4] != b"RIFF" or data[8:12] != b"WAVE":
        raise ValueError(f"{path} is not a WAV file")
    at, form, body = 12, None, b""
    while at + 8 <= len(data):
        tag, size = data[at:at + 4], struct.unpack("<I", data[at + 4:at + 8])[0]
        if tag == b"fmt ":
            form = struct.unpack("<HHIIHH", data[at + 8:at + 24])
        elif tag == b"data":
            body = data[at + 8:at + 8 + size]
        at += 8 + size + (size & 1)
    _, channels, rate, _, _, bits = form
    if bits == 16:
        raw = array.array("h", body[:len(body) // 2 * 2])
        if sys.byteorder == "big":
            raw.byteswap()
        flat = [v / 32768 for v in raw]
    elif bits == 24:
        body = body[:len(body) // 3 * 3]
        flat = [((h ^ 128) * 65536 + m * 256 + low - 8388608) / 8388608
                for low, m, h in zip(body[0::3], body[1::3], body[2::3])]
    else:
        raise ValueError(f"{path}: {bits} bits per sample")
    left = flat[0::channels]
    return left, (flat[1::channels] if channels > 1 else list(left)), rate


STEPS = [7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60,
         66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371,
         408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707,
         1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132,
         7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623,
         27086, 29794, 32767]
SHIFT = [-1, -1, -1, -1, 2, 4, 6, 8]
BLOCK = 1024


def adpcm(channels, rate):
    """A standard IMA ADPCM WAV file: four bits per sample."""
    count, per_block = len(channels), (BLOCK - 4) * 2 + 1
    length = len(channels[0])
    size, blocks = BLOCK * count, -(-length // per_block)
    out, index = bytearray(), [0] * count
    padded = [list(c) + [0] * (blocks * per_block - length) for c in channels]
    for b in range(blocks):
        start, coded = b * per_block, []
        for c, samples in enumerate(padded):
            value, i, codes = samples[start], index[c], []
            if b == 0:  # Start near the first step so an attack is not smeared.
                step = max(abs(q - p) for p, q in zip(samples[:9], samples[1:9]))
                i = min(88, bisect.bisect_left(STEPS, step))
            out += struct.pack("<hBB", value, i, 0)
            for sample in samples[start + 1:start + per_block]:
                step, delta = STEPS[i], sample - value
                code = 8 if delta < 0 else 0
                delta, move = abs(delta), step >> 3
                if delta >= step:
                    code, delta, move = code | 4, delta - step, move + step
                if delta >= step >> 1:
                    code, delta, move = code | 2, delta - (step >> 1), move + (step >> 1)
                if delta >= step >> 2:
                    code, move = code | 1, move + (step >> 2)
                value = max(-32768, value - move) if code & 8 else min(32767, value + move)
                i = max(0, min(88, i + SHIFT[code & 7]))
                codes.append(code)
            index[c] = i
            coded.append(bytes(a | b << 4 for a, b in zip(codes[0::2], codes[1::2])))
        for at in range(0, BLOCK - 4, 4):
            for code in coded:
                out += code[at:at + 4]
    form = struct.pack("<HHIIHHHH", 17, count, rate, rate * size // per_block, size, 4, 2, per_block)
    chunks = (b"fmt " + struct.pack("<I", len(form)) + form
              + b"fact" + struct.pack("<II", 4, length)
              + b"data" + struct.pack("<I", len(out)) + bytes(out))
    return b"RIFF" + struct.pack("<I", 4 + len(chunks)) + b"WAVE" + chunks


def decode(data):
    """Channels as integers and the rate, from either kind of file written here."""
    form = struct.unpack("<HHIIHH", data[20:36])
    count, rate = form[1], form[2]
    if form[0] == 1:
        raw = array.array("h", data[44:])
        return [list(raw[c::count]) for c in range(count)], rate
    length, body = struct.unpack("<I", data[48:52])[0], data[60:]
    out = [[] for _ in range(count)]
    for start in range(0, len(body), BLOCK * count):
        block = body[start:start + BLOCK * count]
        for c in range(count):
            value, i, _ = struct.unpack("<hBB", block[c * 4:c * 4 + 4])
            out[c].append(value)
            for at in range(count * 4 + c * 4, len(block), count * 4):
                for byte in block[at:at + 4]:
                    for code in (byte & 15, byte >> 4):
                        step = STEPS[i]
                        move = ((step >> 3) + (step if code & 4 else 0)
                                + (step >> 1 if code & 2 else 0) + (step >> 2 if code & 1 else 0))
                        value = max(-32768, min(32767, value - move if code & 8 else value + move))
                        i = max(0, min(88, i + SHIFT[code & 7]))
                        out[c].append(value)
    return [c[:length] for c in out], rate


def pcm(channels, rate):
    count, flat = len(channels), array.array("h", [0]) * (len(channels) * len(channels[0]))
    for c, samples in enumerate(channels):
        flat[c::count] = array.array("h", samples)
    if sys.byteorder == "big":
        flat.byteswap()
    body = flat.tobytes()
    return (b"RIFF" + struct.pack("<I", 36 + len(body)) + b"WAVEfmt "
            + struct.pack("<IHHIIHH", 16, 1, count, rate, rate * count * 2, count * 2, 16)
            + b"data" + struct.pack("<I", len(body)) + body)


# --- Signal processing on plain lists ----------------------------------------------------------
def db(value):
    return 10 ** (value / 20)


def biquad(x, b0, b1, b2, a1, a2):
    out, s1, s2 = [], 0.0, 0.0
    push = out.append
    for v in x:
        y = b0 * v + s1
        s1 = b1 * v - a1 * y + s2
        s2 = b2 * v - a2 * y
        push(y)
    return out


def shape(kind, x, freq, q=0.707, gain=0.0):
    w = 2 * math.pi * min(freq, RATE * 0.45) / RATE
    cos, alpha = math.cos(w), math.sin(w) / (2 * q)
    if kind == "low":
        b = ((1 - cos) / 2, 1 - cos, (1 - cos) / 2)
        a = (1 + alpha, -2 * cos, 1 - alpha)
    elif kind == "high":
        b = ((1 + cos) / 2, -1 - cos, (1 + cos) / 2)
        a = (1 + alpha, -2 * cos, 1 - alpha)
    elif kind == "band":
        b = (alpha, 0.0, -alpha)
        a = (1 + alpha, -2 * cos, 1 - alpha)
    else:  # bell
        amp = 10 ** (gain / 40)
        b = (1 + alpha * amp, -2 * cos, 1 - alpha * amp)
        a = (1 + alpha / amp, -2 * cos, 1 - alpha / amp)
    return biquad(x, b[0] / a[0], b[1] / a[0], b[2] / a[0], a[1] / a[0], a[2] / a[0])


def low(x, freq, q=0.707):
    return shape("low", x, freq, q)


def high(x, freq, q=0.707):
    return shape("high", x, freq, q)


def resample(x, step):
    """Read x at another speed. Four-point interpolation, low-passed first when speeding up."""
    if abs(step - 1) < 1e-9:
        return list(x)
    if step > 1.05:
        x = low(low(x, RATE * 0.46 / step), RATE * 0.46 / step)
    x = [0.0, *x, 0.0, 0.0, 0.0]
    out, at, end = [], 1.0, len(x) - 3
    push = out.append
    while at < end:
        i = int(at)
        t = at - i
        a, b, c, d = x[i - 1], x[i], x[i + 1], x[i + 2]
        push(b + 0.5 * t * (c - a + t * (2 * a - 5 * b + 4 * c - d + t * (3 * (b - c) + d - a))))
        at += step
    return out


def decimate(x, rate):
    """To a lower output rate with a windowed-sinc filter."""
    if rate == RATE:
        return x
    ratio, half = RATE / rate, 24
    phases, cut = 147 * 4, 0.92 * rate / RATE
    table = []
    for p in range(phases):
        row = []
        for k in range(-half + 1, half + 1):
            t = k - p / phases
            window = 0.5 + 0.5 * math.cos(math.pi * t / half) if abs(t) < half else 0.0
            row.append(window * (cut if t == 0 else math.sin(math.pi * cut * t) / (math.pi * t)))
        total = sum(row)
        table.append([v / total for v in row])
    pad = [0.0] * half
    x, out, mul = pad + x + pad, [], operator.mul
    for n in range(int((len(x) - 2 * half) / ratio)):
        at = n * ratio
        i = int(at)
        row = table[int((at - i) * phases)]
        out.append(sum(map(mul, row, x[i + 1:i + 1 + 2 * half])))
    return out


def fade(x, attack=0.002, release=0.02):
    n, m = min(len(x), int(attack * RATE)), min(len(x), int(release * RATE))
    for i in range(n):
        x[i] *= 0.5 - 0.5 * math.cos(math.pi * i / n)
    for i in range(m):
        x[-1 - i] *= 0.5 - 0.5 * math.cos(math.pi * i / m)
    return x


def curve(x, points):
    """Multiply by straight lines between (seconds, gain) points."""
    out, spots = [], [(int(t * RATE), g) for t, g in points]
    spots.append((max(len(x), spots[-1][0] + 1), spots[-1][1]))
    for (a, g), (b, h) in zip(spots, spots[1:]):
        width = max(1, b - a)
        out += [v * (g + (h - g) * i / width) for i, v in enumerate(x[a:b])]
    return out


class Mix:
    """A stereo buffer that grows as sounds are placed on it."""

    def __init__(self):
        self.left, self.right = [], []

    def add(self, at, sound, gain=1.0, pan=0.0):
        """pan runs from -1 (left) to 1 (right). A mono sound is a list, a stereo one a pair."""
        left, right = sound if isinstance(sound, tuple) else (sound, sound)
        angle = (pan + 1) * math.pi / 4
        for own, new, g in ((self.left, left, math.cos(angle)), (self.right, right, math.sin(angle))):
            start, g = int(at * RATE), g * gain * math.sqrt(2)
            if len(own) < start + len(new):
                own.extend([0.0] * (start + len(new) - len(own)))
            own[start:start + len(new)] = [a + b * g for a, b in zip(own[start:], new)]
        n = max(len(self.left), len(self.right))
        for own in (self.left, self.right):
            own.extend([0.0] * (n - len(own)))
        return self

    def each(self, change):
        self.left, self.right = change(self.left), change(self.right)
        return self

    def pair(self):
        return self.left, self.right


def comb(x, size, feedback, damp):
    ring, i, held, out = [0.0] * size, 0, 0.0, []
    push, keep = out.append, 1 - damp
    for v in x:
        y = ring[i]
        held = y * keep + held * damp
        ring[i] = v + held * feedback
        push(y)
        i += 1
        if i == size:
            i = 0
    return out


def allpass(x, size, g=0.5):
    ring, i, out = [0.0] * size, 0, []
    push = out.append
    for v in x:
        y = ring[i]
        w = v + y * g
        ring[i] = w
        push(y - w * g)
        i += 1
        if i == size:
            i = 0
    return out


def room(mix, seconds=0.6, wet=0.2, size=1.0, damp=0.35, tail=None):
    """A plain reverberant room: eight damped combs and four diffusers on each side."""
    tail = seconds if tail is None else tail
    extra = [0.0] * int(tail * RATE)
    source = [0.5 * (a + b) for a, b in zip(mix.left, mix.right)] + extra
    source = low(high(source, 140), 7000)
    wets = []
    for side in (0, 23):
        total = [0.0] * len(source)
        for base in (1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617):
            delay = int((base + side) * size)
            line = comb(source, delay, 10 ** (-3 * delay / RATE / seconds), damp)
            total = list(map(operator.add, total, line))
        for base in (556, 441, 341, 225):
            total = allpass(total, int((base + side) * size))
        wets.append(total)
    k = wet * 0.18
    for own, line in ((mix.left, wets[0]), (mix.right, wets[1])):
        own.extend(extra)
        own[:] = [a + b * k for a, b in zip(own, line)]
    return mix


# --- Instruments -------------------------------------------------------------------------------
NOTES = {n: i for i, n in enumerate(["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"])}


def midi(name):
    return 12 * (int(name[-1]) + 1) + NOTES[name[:-1]]


def bank(pattern, notes, shift=12):
    """The files of one instrument. Both libraries name most notes an octave low."""
    return [(midi(n) + shift, pattern.format(n)) for n in notes.split()]


VSCO_CELLO = "vsco:Strings/Cello Section/susvib/susvib_{}_v1_1.wav"
BANKS = {
    "cello": bank(VSCO_CELLO, "C1 E1 G1 B1 D2 F2 A2 C3 E3 G3 B3 D4 F4"),
    "viola": bank("vsco:Strings/Viola Section/susvib/ViolaEns_susvib_{}_v1_1.wav",
                  "C2 D2 E2 G2 B2 D3 F3 A3 C4 E4 G4"),
    "violin": bank("vsco:Strings/Violin Section/susVib/VlnEns_susVib_{}_v1.wav",
                   "G2 A2 B2 D3 F#3 A3 C4 E4 G4 B4 D5"),
    "bass": bank("vsco:Strings/Solo Contrabass/SusNV/BKCtbss_SusNV_{}_v3_rr1.wav",
                 "E0 F#0 G0 A#0 C1 D1 E1 F#1 G#1 A1"),
    "bass_trem": bank("vsco:Strings/Solo Contrabass/Trem/BKCtbss_Trem_{}_v1_rr1.wav", "E0 G0 C1 E1"),
    "bass_pizz": bank("vsco:Strings/Solo Contrabass/Pizz/BKCtbss_Pizz_{}_v1_rr1.wav",
                      "A#0 C1 D1 G#1 A1 C#2 E2"),
    "cello_trem": bank("vsco:Strings/Cello Section/trem/trem_{}_v1_1.wav", "G1 D2"),
    "horn": bank("vsco:Brass/F Horn/sus/MOHorn_sus_{}_v1_1.wav",
                 "A0 C1 D#1 G1 A#1 D2 F2 A2 C3 D4 F4"),
    "horn_loud": bank("vsco:Brass/F Horn/sus/MOHorn_sus_{}_v3_1.wav", "C1 D#1 G1 A#1 D2 F2 A2 C3"),
    "trombone": bank("vsco:Brass/Tenor Trombone/sus/tenortbn_sus_{}_v3_1.wav",
                     "D#1 F1 A#1 D2 F2 C3 C#3 D#3 F3"),
    "trombone_low": bank("vsco:Brass/Tenor Trombone/sus/tenortbn_sus_{}_v2_1.wav",
                         "A#0 C#1 D#1 F1 A#1 D2 F2 C3 D#3"),
    "tuba": bank("vsco:Brass/Tuba/sus/Tuba3_sus_{}_v3_rr1_Mid.wav", "A#0 D#1 F1 A#1 D2 F2"),
    "trumpet": bank("vsco:Brass/Trumpet/sus/Sum_SHTrumpet_sus_{}_v3_rr1.wav",
                    "F2 A2 C3 D#3 G3 A#3 D4 F4"),
    "harp": bank("vcsl:Chordophones/Composite Chordophones/Concert Harp/KSHarp_{}_mf1.wav",
                 "D2 F2 A2 E3 G3 B3 D4 F4 A4 C5 E5 G5 B5 D6", 0),
    "vibes": bank(IDIO + "Vibraphone/Soft Mallets/Vibes_soft_{}_v2_rr1_Main.wav",
                  "C3 E3 G3 B3 D4 F4 A4 C5 E5"),
    "vibes_bowed": bank(IDIO + "Vibraphone/Bowed/Vibes_bowed_{}_rr1_Main.wav", "E3 G3 D4 A4"),
    "chime": bank(IDIO + "Hand Chimes/sus_{}_r01_main.wav",
                  "C3 D3 E3 F#3 G#3 A#3 C4 D4 E4 F#4 G#4 A4 C5 D5 E5 F#5"),
    "bell": bank(IDIO + "Tubular Bells 1/chimes_{}_ff_rr1.wav", "D3 G#3 A#3"),
}


def sample(name, shift=0.0, seconds=None, release=0.05, attack=0.0005, stereo=True, skip=0.0):
    """One recording, cut at its attack and brought to full scale, moved by semitones."""
    left, right, rate = read_wav(source_file(name))
    peak = max(max(map(abs, left)), max(map(abs, right))) or 1.0
    limit = 0.04 * peak
    start = next(i for i, (a, b) in enumerate(zip(left, right)) if abs(a) > limit or abs(b) > limit)
    start = max(0, start - int(0.002 * rate)) + int(skip * rate)
    step = rate / RATE * 2 ** (shift / 12)
    end = len(left) if seconds is None else start + int(seconds * RATE * step) + 8
    sides = []
    for side in (left, right) if stereo else (left,):
        part = resample([v / peak for v in side[start:end]], step)
        sides.append(fade(part[:None if seconds is None else int(seconds * RATE)], attack, release))
    return tuple(sides) if stereo else sides[0]


def note(instrument, pitch, seconds, attack=0.01, release=0.3, skip=0.0):
    pitch = midi(pitch) if isinstance(pitch, str) else pitch
    root, name = min(BANKS[instrument], key=lambda entry: (abs(entry[0] - pitch), entry[0]))
    return sample(name, pitch - root, seconds, release, attack, skip=skip)


def chord(mix, at, instrument, pitches, seconds, gain=1.0, attack=0.05, release=0.6, spread=0.5,
          strum=0.0, skip=0.0):
    names = pitches.split()
    for i, pitch in enumerate(names):
        pan = 0.0 if len(names) == 1 else spread * (2 * i / (len(names) - 1) - 1)
        mix.add(at + i * strum, note(instrument, pitch, seconds, attack, release, skip),
                gain / math.sqrt(len(names)), pan)
    return mix


# --- Synthesised materials -----------------------------------------------------------------------
def noise(rng, seconds):
    draw = rng.random
    return [draw() * 2 - 1 for _ in range(int(seconds * RATE))]


def paper(rng, seconds, bright=1.0, crackle=60, body=0.5):
    """A sheet sliding on another: airy friction with small fibres catching."""
    air = noise(rng, seconds)
    air = low(high(air, 1300 * bright), 6200 * bright)
    held, target, out = 0.0, 0.0, []
    for i, v in enumerate(air):  # Uneven speed of the hand.
        if i % 900 == 0:
            target = rng.uniform(0.25, 1.0)
        held += (target - held) * 0.004
        out.append(v * held * body)
    for _ in range(int(crackle * seconds)):
        at, size = rng.randrange(len(out)), rng.randrange(20, 160)
        level = rng.uniform(0.1, 0.9) ** 2
        for i in range(min(size, len(out) - at)):
            out[at + i] += (rng.random() * 2 - 1) * level * math.exp(-5 * i / size)
    return low(shape("bell", high(out, 700), 2600 * bright, 0.8, 4.0), 8500)


def sweep(x, rise=0.4):
    """Louder towards `rise` of the way through, then away."""
    n = len(x)
    top = max(1, int(n * rise))
    return [v * (math.sin(0.5 * math.pi * i / top) ** 2 if i < top
                 else math.cos(0.5 * math.pi * (i - top) / max(1, n - top)) ** 2)
            for i, v in enumerate(x)]


def pen(rng, seconds):
    """A nib writing a quick signature."""
    grain = shape("band", noise(rng, seconds), 3400, 1.1)
    under = shape("band", noise(rng, seconds), 900, 1.5)
    out, level, target, i = [], 0.0, 0.0, 0
    while i < len(grain):
        stroke = rng.randrange(int(0.035 * RATE), int(0.11 * RATE))
        target = 0.0 if rng.random() < 0.14 else rng.uniform(0.45, 1.0)
        for k in range(min(stroke, len(grain) - i)):
            level += (target * math.sin(math.pi * k / stroke) ** 0.5 - level) * 0.02
            out.append((grain[i + k] * 1.2 + under[i + k] * 0.9) * level)
        i += stroke
    return fade(low(out, 7000), 0.01, 0.06)


def tear(rng, seconds):
    """Thick paper torn in one pull."""
    out = [0.3 * v for v in noise(rng, seconds)]
    at = 0
    while at < len(out):
        size, level = rng.randrange(60, 260), rng.uniform(0.3, 1.0)
        for i in range(min(size, len(out) - at)):
            out[at + i] += (rng.random() * 2 - 1) * level * math.exp(-4 * i / size)
        at += rng.randrange(90, 420)
    out = low(high(out, 900), 7000)
    return fade(sweep(shape("bell", out, 2200, 0.9, 5.0), 0.65), 0.004, 0.05)


def thud(freq, seconds, drop=0.35):
    """A soft blow on something heavy."""
    out, phase = [], 0.0
    for i in range(int(seconds * RATE)):
        t = i / RATE
        phase += 2 * math.pi * freq * (1 + drop * math.exp(-t * 38)) / RATE
        out.append(math.sin(phase) * math.exp(-t * 6.5 / seconds))
    return fade(out, 0.003, 0.03)


def crowd(rng, seconds, voices=34, pitch=150.0):
    """Many people calling at once, too far off to make out words."""
    n = int(seconds * RATE)
    excite = [[0.0] * n for _ in range(4)]
    for v in range(voices):
        bus = excite[v % 4]
        base = pitch * rng.choice((0.8, 0.95, 1.1, 1.5, 1.8)) * rng.uniform(0.92, 1.1)
        i, phase = rng.randrange(int(0.4 * RATE)), 0.0
        while i < n:
            size = int(rng.uniform(0.12, 0.42) * RATE)
            loud, bend = rng.uniform(0.3, 1.0), rng.uniform(-0.12, 0.2)
            for k in range(min(size, n - i)):
                u = k / size
                phase += base * (1 + bend * u) / RATE
                saw = phase % 1.0
                bus[i + k] += loud * math.sin(math.pi * u) * ((1 - saw) ** 3 - 0.25)
            i += size + int(rng.uniform(0.02, 0.3) * RATE)
    breath = noise(rng, seconds)
    out = [0.0] * n
    vowels = ((700, 1150, 2500), (550, 900, 2400), (420, 1900, 2550), (620, 1350, 2450))
    for bus, formants in zip(excite, vowels):
        bus = [a + 0.25 * b for a, b in zip(bus, breath)]
        for level, freq in zip((1.0, 0.55, 0.2), formants):
            out = [a + level * b for a, b in zip(out, shape("band", bus, freq, 4.0))]
    return low(high(out, 180), 3800)


def rumble(rng, seconds, top=90.0):
    """Air and ground moving a long way off."""
    x = low(low(noise(rng, seconds), top), top * 1.4)
    slow = low([rng.random() * 2 - 1 for _ in range(len(x) // 441 + 2)], 900)
    peak = max(map(abs, slow)) or 1.0
    out = []
    for i, v in enumerate(x):
        k, t = divmod(i / 441, 1)
        a, b = slow[int(k)], slow[int(k) + 1]
        out.append(v * (1 + 0.6 * (a + (b - a) * t) / peak))
    return out


# --- The sounds ------------------------------------------------------------------------------------
CUES = {}


def cue(name, group, kind, takes=1):
    """group sets the loudness; kind the file format."""
    def keep(make):
        CUES[name] = (group, kind, takes, make)
        return make
    return keep


CAJON = IDIO + "Cajon/Cajon_hit{}.wav"
WOOD = IDIO + "Woodblock/wood_click_{}.wav"
PEDAL = "vcsl:Chordophones/Zithers/Upright Piano, Knight/Pedal/{}.wav"
KEYS = "vcsl:Chordophones/Zithers/Upright Piano, Knight/Releases/Player_rel_rr1_{}.wav"
TOMTOM = DRUM + "Frame Drum/HDrumL_{}_Sum.wav"
BIG = DRUM + "Bass Drum 2/bassdrum_{}.wav"
SNARE = DRUM + "Snare Drum, Rope Tension/Low/RopeSnare_low_{}.wav"
TIMP = DRUM + "Timpani 1/Hit/Timpani{}_Sum.wav"
CYMBAL = IDIO + "Suspended Cymbal 1/susCymb1_{}.wav"


@cue("press", "interface", "pcm", 3)
def press(rng, take):
    """A wooden key under a felt pad."""
    m = Mix().add(0, low(sample(WOOD.format(f"pp_rr{take + 1}"), -9 - take, 0.09, 0.05, stereo=False), 2600), 0.7)
    return m.add(0, low(sample(CAJON.format("2_pp_rr1"), 3 + take, 0.09, 0.05, stereo=False), 900), 0.55)


@cue("tab", "interface", "pcm", 2)
def tab(rng, take):
    """A folder pulled across the desk."""
    m = Mix().add(0, sweep(paper(rng, 0.19, 0.9, 50), 0.35), 0.5)
    return m.add(0.105, low(sample(CAJON.format(f"2_pp_rr{take + 1}"), 1, 0.13, 0.07, stereo=False), 1000), 0.6)


@cue("open", "interface", "pcm")
def open_(rng, take):
    """A drawer: wood, then paper rising."""
    m = Mix().add(0, low(sample(CAJON.format("3_p_rr1"), -2, 0.16, 0.08, stereo=False), 1100), 0.6)
    return m.add(0.03, sweep(paper(rng, 0.26, 1.05, 45), 0.6), 0.42)


@cue("close", "interface", "pcm")
def close(rng, take):
    """The drawer shut again."""
    m = Mix().add(0, sweep(paper(rng, 0.17, 0.8, 40), 0.3), 0.36)
    return m.add(0.11, low(sample(CAJON.format("3_p_rr2"), -5, 0.18, 0.1, stereo=False), 850), 0.75)


@cue("order", "interface_strong", "pcm", 2)
def order(rng, take):
    """A stamp on paper: the lift, the blow, the desk under it."""
    m = Mix().add(0, sweep(paper(rng, 0.09, 1.0, 40), 0.7), 0.16)
    hit = sample(CAJON.format(f"3_mp_rr{take + 1}"), -4, 0.3, 0.16, stereo=False)
    m.add(0.085, low(hit, 1500), 0.9)
    m.add(0.085, low(sample(IDIO + f"Slapstick/slapstick_quiet_rr{take + 1}.wav", -7, 0.12, 0.08, stereo=False), 2600), 0.28)
    m.add(0.083, thud(74, 0.2), 0.4)
    m.add(0.225, low(sample(WOOD.format("pp_rr2"), -14, 0.08, 0.05, stereo=False), 1700), 0.2)
    return room(m, 0.22, 0.25, 0.6, 0.5, 0.18)


@cue("refused", "interface_strong", "pcm")
def refused(rng, take):
    """Two dull knocks on the table."""
    m = Mix()
    for at, name, gain in ((0, "2_mp_rr1", 0.75), (0.135, "2_mp_rr2", 0.9)):
        m.add(at, low(sample(CAJON.format(name), -6, 0.2, 0.12, stereo=False), 520), gain)
        m.add(at, thud(98 if at == 0 else 87, 0.16, 0.1), 0.25)
    return room(m, 0.2, 0.2, 0.6, 0.6, 0.15)


@cue("step", "interface_soft", "pcm", 2)
def step(rng, take):
    """One notch of a ratchet."""
    return Mix().add(0, low(sample(WOOD.format(f"pp_rr{take + 2}"), -3 - 2 * take, 0.05, 0.03, stereo=False), 3400), 0.6)


@cue("country", "interface", "pcm")
def country(rng, take):
    """A pin set in the map, with a little brass in it."""
    m = Mix().add(0, low(sample(WOOD.format("mp"), -8, 0.08, 0.05, stereo=False), 2800), 0.55)
    ring = note("chime", "D6", 0.45, 0.002, 0.35)
    return m.add(0.004, [low(c, 4200) for c in ring][0], 0.13)


@cue("clock", "interface", "pcm")
def clock(rng, take):
    """One beat of a heavy clock. The game plays it higher for each faster speed."""
    m = Mix().add(0, low(sample(IDIO + "Claves/Claves2_Hit_v2_rr1_Mid.wav", -17, 0.13, 0.09, stereo=False), 2300), 0.6)
    return m.add(0, low(sample(CAJON.format("2_pp_rr2"), 4, 0.11, 0.06, stereo=False), 800), 0.55)


@cue("pause", "interface", "pcm")
def pause(rng, take):
    """The clock caught and held."""
    m = Mix().add(0, low(sample(IDIO + "Claves/Claves2_Hit_v2_rr1_Mid.wav", -22, 0.12, 0.08, stereo=False), 1700), 0.5)
    return m.add(0.075, low(sample(CAJON.format("2_mp_rr1"), -5, 0.2, 0.12, stereo=False), 620), 0.7)


@cue("saved", "interface_strong", "pcm")
def saved(rng, take):
    """A heavy book closed and pushed onto its shelf."""
    m = Mix().add(0, sweep(paper(rng, 0.2, 0.8, 55), 0.75), 0.34)
    m.add(0.17, low(sample(CAJON.format("3_mp_rr2"), -7, 0.26, 0.15, stereo=False), 900), 0.8)
    m.add(0.34, low(sample(CAJON.format("2_pp_rr1"), -3, 0.16, 0.1, stereo=False), 700), 0.45)
    return room(m, 0.25, 0.25, 0.7, 0.5, 0.2)


@cue("loaded", "interface_strong", "pcm")
def loaded(rng, take):
    """The book taken down and opened."""
    m = Mix().add(0, low(sample(CAJON.format("2_pp_rr2"), -2, 0.14, 0.08, stereo=False), 800), 0.45)
    m.add(0.1, sweep(paper(rng, 0.34, 0.95, 60), 0.35), 0.36)
    m.add(0.36, low(sample(CAJON.format("3_p_rr1"), -4, 0.2, 0.12, stereo=False), 900), 0.6)
    return room(m, 0.25, 0.25, 0.7, 0.5, 0.2)


@cue("letter", "event", "adpcm")
def letter(rng, take):
    """An envelope laid on the desk, and two quiet harp notes."""
    m = Mix().add(0, sweep(paper(rng, 0.3, 1.0, 60), 0.5), 0.3, -0.2)
    m.add(0.24, low(sample(CAJON.format("2_pp_rr1"), -1, 0.16, 0.1, stereo=False), 900), 0.4, -0.1)
    m.add(0.34, note("harp", "A4", 1.6, 0.002, 0.9), 0.42, -0.15)
    m.add(0.52, note("harp", "D5", 1.7, 0.002, 1.0), 0.42, 0.15)
    return room(m, 0.9, 0.3)


@cue("decision", "event", "adpcm")
def decision(rng, take):
    """A desk bell answered by plucked basses: somebody is waiting."""
    m = Mix().add(0, note("chime", "D5", 2.0, 0.002, 1.2), 0.4, 0.15)
    m.add(0.26, note("chime", "A4", 2.2, 0.002, 1.4), 0.45, -0.15)
    m.add(0.02, note("bass_pizz", "D2", 1.0, 0.002, 0.5), 0.55)
    m.add(0.28, note("bass_pizz", "A1", 1.3, 0.002, 0.6), 0.6)
    return room(m, 1.0, 0.3)


@cue("notice", "event", "adpcm")
def notice(rng, take):
    """A soft roll of the drum and a low muted horn."""
    m = Mix().add(0, sample(TIMP.format("3_Hit_v3_rr1"), 0, 1.2, 0.7), 0.5, 0.2)
    m.add(0.16, sample(TIMP.format("3_Hit_v3_rr2"), 0, 1.4, 0.9), 0.62, 0.2)
    m.each(lambda x: low(x, 1200))
    m.add(0.12, note("horn", "A3", 1.3, 0.06, 0.8, 0.05), 0.4, -0.25)
    return room(m, 1.0, 0.3)


@cue("alarm", "event", "adpcm")
def alarm(rng, take):
    """Two blows and brass a half-step apart: this cannot wait."""
    m = Mix().add(0, sample(TIMP.format("2_Hit_v4_rr1"), 3, 1.0, 0.6), 0.6, 0.15)
    m.add(0.2, sample(TIMP.format("2_Hit_v4_rr2"), 3, 1.7, 1.1), 0.75, 0.15)
    chord(m, 0.2, "trombone_low", "D3 D#3", 1.5, 0.42, 0.03, 0.9, 0.3, skip=0.04)
    m.add(0.2, note("tuba", "D2", 1.4, 0.02, 0.8, 0.02), 0.4)
    m.each(lambda x: low(x, 3600))
    return room(m, 1.2, 0.3)


@cue("election", "event_big", "adpcm")
def election(rng, take):
    """Results night: a bell, strings opening out, a hall applauding."""
    m = Mix().add(0, note("bell", "D4", 3.2, 0.002, 1.8), 0.34, 0.1)
    chord(m, 0.1, "cello", "D3 A3", 3.0, 0.5, 0.35, 1.4, 0.4)
    chord(m, 0.5, "viola", "F#4 A4", 2.7, 0.5, 0.4, 1.4, 0.4)
    claps = Mix()
    hands = [sample(IDIO + f"Claps/Clap_rr{i}.wav", 0, 0.16, 0.1, stereo=False) for i in range(1, 7)]
    hands += [resample(h, s) for h in hands for s in (0.84, 1.17)]
    for _ in range(230):
        at = rng.triangular(0.5, 3.4, 1.2)
        claps.add(at, rng.choice(hands), rng.uniform(0.15, 0.7), rng.uniform(-0.9, 0.9))
    claps.each(lambda x: low(high(x, 500), 3800))
    m.add(0, room(claps, 1.3, 0.8, 1.2, 0.4, 0.4).pair(), 0.16)
    return room(m, 1.4, 0.25, tail=0.6)


@cue("law_passed", "event", "adpcm")
def law_passed(rng, take):
    """The gavel twice, and a horn rising a fourth."""
    m = Mix()
    for at, gain in ((0, 0.8), (0.24, 1.0)):
        m.add(at, tuple(low(c, 2600) for c in sample(WOOD.format("f_rr1"), -13, 0.25, 0.15)), 0.6 * gain)
        m.add(at, tuple(low(c, 900) for c in sample(CAJON.format("3_mp_rr1"), 0, 0.25, 0.15)), 0.5 * gain)
    m.add(0.42, note("horn", "A3", 0.6, 0.03, 0.3, 0.05), 0.34, -0.2)
    m.add(0.72, note("horn", "D4", 1.6, 0.03, 1.0, 0.05), 0.4, -0.2)
    chord(m, 0.72, "cello", "D3 F#3", 1.6, 0.3, 0.15, 1.0, 0.3)
    return room(m, 1.1, 0.3)


@cue("law_failed", "event", "adpcm")
def law_failed(rng, take):
    """One blow of the gavel and cellos going down."""
    m = Mix()
    m.add(0, tuple(low(c, 2000) for c in sample(WOOD.format("f_rr2"), -15, 0.25, 0.15)), 0.6)
    m.add(0, tuple(low(c, 800) for c in sample(CAJON.format("3_mp_rr2"), -3, 0.3, 0.2)), 0.6)
    chord(m, 0.28, "cello", "F3 A3", 0.7, 0.42, 0.08, 0.35, 0.3, skip=0.12)
    chord(m, 0.78, "cello", "D3 G#3", 1.5, 0.42, 0.08, 1.0, 0.3, skip=0.12)
    return room(m, 1.1, 0.3)


@cue("treaty_signed", "event_big", "adpcm")
def treaty_signed(rng, take):
    """Two signatures, then harp and strings in the major."""
    m = Mix().add(0, pen(rng, 0.55), 0.6, -0.35)
    m.add(0.66, pen(rng, 0.5), 0.55, 0.35)
    chord(m, 1.15, "harp", "D3 A3 D4 F#4 A4 D5", 2.6, 0.9, 0.002, 1.5, 0.5, 0.075)
    chord(m, 1.2, "cello", "D3 A3", 2.6, 0.45, 0.3, 1.4, 0.4)
    chord(m, 1.3, "viola", "F#4", 2.5, 0.28, 0.35, 1.4)
    return room(m, 1.4, 0.3, tail=0.8)


@cue("treaty_broken", "event_big", "adpcm")
def treaty_broken(rng, take):
    """The paper torn, a low string, brass that does not agree."""
    m = Mix().add(0, tear(rng, 0.42), 0.55, -0.1)
    m.add(0.4, sample(BIG.format("hit_mp1"), 0, 2.0, 1.2), 0.5)
    chord(m, 0.42, "trombone_low", "D3 G#3", 1.7, 0.42, 0.04, 1.1, 0.4, skip=0.04)
    m.add(0.42, note("bass", "D2", 2.0, 0.03, 1.2, 0.1), 0.4)
    return room(m, 1.3, 0.3)


@cue("crisis", "event_big", "adpcm")
def crisis(rng, take):
    """A cymbal swelling under trembling basses, then one low blow."""
    m = Mix().add(0, tuple(low(c, 5200) for c in sample(CYMBAL.format("cresc_2s"), -3, 3.4, 1.6)), 0.3)
    m.add(0, note("bass_trem", "D2", 3.4, 0.7, 1.4), 0.5, -0.2)
    m.add(0, note("cello_trem", "D#3", 3.3, 0.9, 1.4), 0.26, 0.3)
    m.add(1.72, sample(TIMP.format("2_Hit_v4_rr1"), 3, 2.0, 1.2), 0.6, 0.1)
    m.add(1.72, sample(BIG.format("hit_mf1"), 0, 2.0, 1.2), 0.45)
    return room(m, 1.4, 0.25)


@cue("brink", "event_big", "adpcm")
def brink(rng, take):
    """A heart beating faster under a held discord that stops short."""
    m, at, gap = Mix(), 0.0, 0.72
    drum = sample(BIG.format("hit_mp1"), 2, 0.55, 0.3)
    for i in range(6):
        m.add(at, drum, 0.42 + 0.09 * i)
        m.add(at + 0.17, drum, 0.3 + 0.07 * i)
        at, gap = at + gap, gap * 0.84
    end = at
    m.add(0, curve_pair(note("violin", "D#5", end, 0.8, 0.03), end), 0.2, 0.3)
    m.add(0, curve_pair(note("viola", "D5", end, 0.8, 0.03), end), 0.2, -0.3)
    m.add(0, curve_pair(note("bass_trem", "D2", end, 0.6, 0.03), end), 0.45)
    return room(m, 1.2, 0.35, tail=1.0)


def curve_pair(pair, end):
    return tuple(curve(c, [(0, 0.15), (end * 0.6, 0.5), (end, 1.0)]) for c in pair)


@cue("war", "event_top", "adpcm")
def war(rng, take):
    """Great drum, gong, field drums and low brass on an open fifth with a wrong note in it."""
    m = Mix().add(0, sample(BIG.format("hit_ff"), 0, 3.0, 1.8), 0.9)
    m.add(0.01, sample(IDIO + "Gong 1/gong_f.wav", -2, 5.4, 3.0), 0.42, 0.1)
    for at in (0.0, 1.55, 3.1):
        m.add(at, sample(TIMP.format("2_Hit_v4_rr1"), 3, 1.8, 1.0), 0.55, 0.25)
        m.add(at, note("tuba", "D2", 1.9, 0.02, 0.7, 0.02), 0.45)
        chord(m, at, "trombone", "D3 A3", 1.8, 0.55, 0.02, 0.7, 0.4, skip=0.03)
    chord(m, 1.55, "horn_loud", "D3 D#4", 1.9, 0.45, 0.03, 0.8, 0.5, skip=0.04)
    chord(m, 3.1, "horn_loud", "D4 G#3", 2.2, 0.5, 0.03, 1.3, 0.5, skip=0.04)
    m.add(3.1, sample(BIG.format("hit_ff"), 0, 2.6, 1.6), 0.8)
    taps = [sample(SNARE.format(f"sn_Main_vl{v}_rr1"), -3, 0.4, 0.25) for v in (1, 2, 3)]
    for beat, level in ((0.775, 1), (0.97, 0), (1.065, 0), (1.16, 1), (1.36, 2),
                        (2.325, 1), (2.52, 0), (2.615, 0), (2.71, 1), (2.91, 2)):
        m.add(beat, taps[level], (0.16, 0.24, 0.36)[level], -0.3)
    return room(m, 1.8, 0.28, 1.15, 0.35, 0.8)


@cue("battle", "event", "adpcm")
def battle(rng, take):
    """Guns over the horizon and a field drum."""
    m = Mix()
    for at, name, gain, pan in ((0, "hit_mf1", 0.8, -0.4), (0.37, "hit_mp1", 0.6, 0.3),
                                (0.92, "hit_mf2", 0.75, 0.1), (1.5, "hit_mp2", 0.5, -0.2)):
        m.add(at, sample(BIG.format(name), -4, 1.6, 1.0), gain, pan)
    m.add(0, fade(rumble(rng, 2.9, 110), 0.02, 1.4), 2.0)
    taps = [sample(SNARE.format(f"tsn_Main_vl{v}_rr1"), -2, 0.35, 0.2) for v in (1, 2, 3)]
    for beat, level in ((0.3, 1), (0.42, 0), (0.54, 0), (0.66, 1), (0.9, 2), (1.2, 1), (1.32, 0), (1.5, 2)):
        m.add(beat, tuple(low(c, 2600) for c in taps[level]), (0.1, 0.16, 0.24)[level], 0.25)
    m.left, m.right = fade(m.left, 0.01, 0.9), fade(m.right, 0.01, 0.9)
    return room(m, 1.4, 0.45, 1.2, 0.5)


@cue("peace", "event_big", "adpcm")
def peace(rng, take):
    """Bells across a town and a quiet major chord."""
    m = Mix()
    for at, pitch, gain in ((0, "D4", 0.4), (0.95, "A4", 0.26), (1.9, "D4", 0.34)):
        m.add(at, tuple(low(c, 4200) for c in note("bell", pitch, 3.2, 0.002, 2.0)), gain, 0.15)
    chord(m, 0.35, "cello", "D3 A3 F#3", 4.2, 0.62, 0.9, 1.9, 0.5)
    chord(m, 0.7, "violin", "D5 A4", 3.9, 0.3, 0.9, 1.9, 0.5)
    return room(m, 2.0, 0.32, 1.15, 0.3, 0.8)


@cue("coup", "event_top", "adpcm")
def coup(rng, take):
    """Boots, a snare roll closing in, one hard chord."""
    m, at = Mix(), 0.0
    boot = tuple(low(c, 900) for c in sample(CAJON.format("3_f_rr1"), -5, 0.3, 0.18))
    for i in range(4):
        m.add(at, boot, 0.4 + 0.1 * i, -0.2 if i % 2 else 0.2)
        m.add(at + 0.02, sample(DRUM + "Legacy Snares/drum3_marching/snare3_p_rr1.wav", -6, 0.25, 0.15), 0.14)
        at += 0.42
    hits = [sample(SNARE.format(f"sn_Main_vl2_rr{r}"), 0, 0.3, 0.18) for r in (1, 2)]
    t, k = 0.6, 0
    while t < 1.66:
        m.add(t, hits[k % 2], 0.05 + 0.3 * ((t - 0.6) / 1.06) ** 2, -0.1)
        t, k = t + 0.052 * rng.uniform(0.94, 1.06), k + 1
    m.add(1.68, sample(BIG.format("hit_f"), 0, 2.4, 1.4), 0.85)
    m.add(1.68, sample(TIMP.format("2_Hit_v4_rr2"), 3, 2.0, 1.2), 0.5, 0.2)
    chord(m, 1.68, "trombone", "D3 F3 A#3", 1.7, 0.7, 0.012, 0.9, 0.5, skip=0.04)
    m.add(1.68, note("tuba", "D2", 1.7, 0.015, 0.9, 0.03), 0.45)
    return room(m, 1.4, 0.3)


@cue("protest", "event", "adpcm")
def protest(rng, take):
    """A square full of people, a whistle, somebody beating a drum."""
    voices = crowd(rng, 3.2)
    peak = max(map(abs, voices))
    other = crowd(rng, 3.2, 26, 165)
    top = max(map(abs, other))
    m = Mix().add(0, ([v / peak for v in voices], [v / top for v in other]), 0.55)
    drum = tuple(low(c, 1500) for c in sample(TOMTOM.format("Hit_v3_rr1"), -3, 0.5, 0.3))
    for beat in (0.2, 0.62, 1.04, 1.25, 1.46, 1.88, 2.3, 2.51, 2.72):
        m.add(beat + rng.uniform(-0.012, 0.012), drum, 0.3, 0.35)
    whistle = sample("vcsl:Aerophones/Edge-blown Aerophones/Ball Whistle/Main_BallWhistle_Short-001.wav", -2, 0.5, 0.2)
    for at, gain in ((0.9, 0.05), (1.62, 0.04)):
        m.add(at, tuple(low(c, 3000) for c in whistle), gain, -0.5)
    clap = sample(IDIO + "Claps/Clap_rr2.wav", 0, 0.16, 0.1)
    for beat in (0.62, 1.46, 2.3):
        for _ in range(7):
            m.add(beat + rng.uniform(0, 0.05), tuple(low(c, 3000) for c in clap), rng.uniform(0.02, 0.07), rng.uniform(-0.8, 0.8))
    for side in (m.left, m.right):
        fade(side, 0.35, 1.1)
    return room(m, 1.1, 0.5, 1.2, 0.5, 0.5)


@cue("technology", "event", "adpcm")
def technology(rng, take):
    """Vibraphone notes climbing: something works for the first time."""
    m = Mix()
    for i, pitch in enumerate(("D4", "A4", "E5", "F#5")):
        m.add(0.13 * i, note("vibes", pitch, 2.0 - 0.1 * i, 0.002, 1.2), 0.4, -0.4 + 0.27 * i)
    m.add(0.05, note("vibes_bowed", "D5", 2.4, 0.4, 1.2, 0.5), 0.1)
    m.add(0, note("cello", "D3", 2.2, 0.2, 1.1), 0.2)
    return room(m, 1.3, 0.3)


@cue("building", "event", "adpcm")
def building(rng, take):
    """Three hammer blows on iron and a horn call."""
    m = Mix()
    anvil = tuple(low(high(c, 300), 4200) for c in sample(IDIO + "Anvil/Anvil_Hit1_v2_rr1_Mid.wav", -5, 0.6, 0.35))
    for at, gain in ((0, 0.13), (0.27, 0.1), (0.54, 0.16)):
        m.add(at, anvil, gain, 0.3)
        m.add(at, tuple(low(c, 1100) for c in sample(CAJON.format("3_mp_rr1"), -4, 0.25, 0.15)), gain * 4, 0.15)
    m.add(0.62, note("horn", "D3", 0.5, 0.03, 0.25, 0.05), 0.34, -0.25)
    m.add(0.9, note("horn", "A3", 1.6, 0.03, 1.0, 0.05), 0.4, -0.25)
    chord(m, 0.9, "cello", "D3 F#3", 1.6, 0.3, 0.12, 1.0, 0.3)
    return room(m, 1.3, 0.35)


@cue("agenda", "event", "adpcm")
def agenda(rng, take):
    """The last page stamped, and a cadence on harp and horn."""
    m = Mix().add(0, tuple(low(c, 1200) for c in sample(CAJON.format("3_mp_rr2"), -4, 0.3, 0.2)), 0.6)
    chord(m, 0.2, "harp", "A3 C#4 E4", 1.2, 0.55, 0.002, 0.8, 0.4, 0.05)
    chord(m, 0.62, "harp", "D3 A3 D4 F#4", 2.0, 0.65, 0.002, 1.2, 0.4, 0.05)
    m.add(0.62, note("horn", "D4", 1.7, 0.05, 1.0, 0.05), 0.24, -0.2)
    return room(m, 1.2, 0.3)


@cue("achievement", "event_big", "adpcm")
def achievement(rng, take):
    """A short brass salute with drum and cymbal."""
    m = Mix()
    for at, high_note, inner, length in ((0, "A4", "D4", 0.34), (0.3, "A4", "D4", 0.2), (0.48, "D5", "F#4", 0.62)):
        m.add(at, note("trumpet", high_note, length, 0.008, 0.12, 0.03), 0.32, 0.2)
        m.add(at, note("horn_loud", inner, length, 0.01, 0.12, 0.05), 0.34, -0.3)
    chord(m, 1.06, "trumpet", "A4 F#4", 1.9, 0.36, 0.012, 1.0, 0.4, skip=0.03)
    m.add(1.06, note("horn_loud", "D4", 2.0, 0.02, 1.1, 0.05), 0.36, -0.3)
    chord(m, 1.06, "trombone", "D3 A3", 2.0, 0.42, 0.02, 1.1, 0.4, skip=0.04)
    m.add(1.06, note("tuba", "D2", 1.9, 0.02, 1.0, 0.03), 0.34)
    for at, gain in ((0, 0.3), (0.48, 0.35), (1.06, 0.6)):
        m.add(at, sample(TIMP.format("2_Hit_v4_rr1"), 3, 1.8, 1.0), gain, 0.15)
    m.add(1.05, sample(IDIO + "Clash Cymbals 1/cymbal_crash1_mp1.wav", -1, 2.4, 1.6), 0.1)
    m.each(lambda x: low(x, 6500))
    return room(m, 1.6, 0.3, tail=0.8)


@cue("nuclear", "event_top", "adpcm")
def nuclear(rng, take):
    """A blow felt more than heard, the ground answering for a long time, then one cold note."""
    m = Mix().add(0, thud(46, 2.6, 0.9), 0.9)
    m.add(0, sample(BIG.format("hit_ff"), -7, 4.0, 2.6), 0.8)
    ground = rumble(rng, 6.4, 120)
    wind = shape("band", noise(rng, 6.4), 420, 0.6)
    m.add(0.03, curve([a * 7 + b * 0.35 for a, b in zip(ground, wind)],
                      [(0, 0.0), (0.12, 1.0), (1.4, 0.55), (4.2, 0.18), (6.4, 0.0)]), 0.55)
    m.add(0.2, sample(IDIO + "Gong 1/gong_mf.wav", -9, 5.8, 3.4), 0.35)
    m.add(2.4, note("vibes_bowed", "D#5", 3.6, 1.2, 1.8, 0.6), 0.07, 0.3)
    m.add(2.4, note("violin", "D5", 3.4, 1.4, 1.7), 0.05, -0.3)
    return room(m, 2.2, 0.3, 1.2, 0.5, 0.4)


@cue("spy", "event", "adpcm")
def spy(rng, take):
    """Plucked basses creeping down, a door."""
    m = Mix()
    for at, pitch, gain in ((0, "D3", 0.5), (0.24, "C#3", 0.5), (0.48, "C3", 0.62)):
        m.add(at, note("bass_pizz", pitch, 0.9, 0.002, 0.5), gain, -0.1)
    m.add(0.1, note("cello_trem", "D3", 1.3, 0.4, 0.4), 0.14, 0.3)
    m.add(0.98, tuple(low(c, 700) for c in sample(CAJON.format("3_f_rr2"), -7, 0.45, 0.3)), 0.75, 0.15)
    m.add(1.06, low(sample(IDIO + "Ratchet/Ratchet1_Crank_rr1_Mid.wav", -9, 0.12, 0.08, stereo=False), 2600), 0.1, 0.2)
    return room(m, 1.1, 0.4)


def loop(mix, seconds, overlap=2.0):
    """Fold the end over the beginning with equal power, so the seam cannot be heard."""
    n, k = int(seconds * RATE), int(overlap * RATE)
    for side in (mix.left, mix.right):
        if len(side) < n + k:
            raise ValueError("the bed is shorter than its loop")
        for i in range(k):
            t = 0.5 * math.pi * i / k
            side[i] = side[i] * math.sin(t) + side[n + i] * math.cos(t)
        del side[n:]
    return mix


def bed_note(m, start, instrument, pitch, length, gain, pan=0.0):
    m.add(start, note(instrument, pitch, length, min(2.2, length / 3), min(2.6, length / 2.5), 0.3), gain, pan)


@cue("bed_calm", "bed", "loop")
def bed_calm(rng, take):
    """A map room at night: ventilation, and strings so soft they are nearly part of it."""
    air = Mix()
    air.add(0, (low(low(noise(rng, 22.4), 420), 700), low(low(noise(rng, 22.4), 420), 700)), 0.28)
    m = Mix().add(0, air.pair())
    for start, pitch, pan in ((0.0, "D3", -0.4), (5.4, "A3", 0.4), (10.8, "G3", 0.1), (15.6, "D3", -0.4)):
        bed_note(m, start, "cello", pitch, 6.8, 0.07, pan)
    for start, pitch in ((2.6, "F#4"), (8.2, "E4"), (13.2, "B3")):
        bed_note(m, start, "viola", pitch, 6.4, 0.045, 0.25)
    return loop(room(m, 2.4, 0.5, 1.2, 0.4, 0.0), 20.0)


@cue("bed_tense", "bed", "loop")
def bed_tense(rng, take):
    """The same room with everybody awake: a low pulse and strings held too close together."""
    m = Mix().add(0, (low(noise(rng, 22.4), 260), low(noise(rng, 22.4), 260)), 0.34)
    for start in (0.0, 4.7, 9.4, 14.1, 17.4):
        bed_note(m, start, "bass", "D2", 6.0 if start < 17 else 4.9, 0.17)
    for start, pitch, pan in ((1.8, "D#4", 0.4), (8.6, "D4", -0.4), (14.6, "C#4", 0.3)):
        bed_note(m, start, "viola", pitch, 6.6, 0.055, pan)
    drum = sample(BIG.format("hit_pp1"), 0, 1.2, 0.7)
    for i in range(11):
        m.add(i * 2.0, drum, 0.2)
        m.add(i * 2.0 + 0.24, drum, 0.12)
    return loop(room(m, 2.0, 0.4, 1.2, 0.4, 0.0), 20.0)


@cue("bed_war", "bed", "loop")
def bed_war(rng, take):
    """Artillery beyond the hills, wind, a bass that never quite resolves."""
    m = Mix().add(0, (rumble(rng, 22.4, 100), rumble(rng, 22.4, 100)), 2.6)
    m.add(0, (shape("band", noise(rng, 22.4), 330, 0.7), shape("band", noise(rng, 22.4), 330, 0.7)), 0.1)
    names = ("hit_mp1", "hit_mp2", "hit_pp1", "hit_pp2")
    at = 0.4
    while at < 21.0:
        gun = sample(BIG.format(rng.choice(names)), rng.uniform(-6, -2), 1.9, 1.3)
        m.add(at, tuple(low(c, 160) for c in gun), rng.uniform(0.2, 0.55), rng.uniform(-0.8, 0.8))
        at += rng.choice((0.35, 0.8, 1.6, 2.4)) * rng.uniform(0.8, 1.2)
    for start, pitch in ((0.0, "D2"), (6.2, "C2"), (12.4, "D2"), (17.2, "D2")):
        bed_note(m, start, "bass", pitch, 7.0 if start < 17 else 5.0, 0.13)
    return loop(room(m, 2.4, 0.5, 1.2, 0.5, 0.0), 20.0)


# --- Finishing and measuring --------------------------------------------------------------------
# Loudness aims at the loudest 0.3 seconds, frequency-weighted as in ITU-R BS.1770.
LEVELS = {"interface_soft": -36.0, "interface": -31.0, "interface_strong": -26.0, "event": -23.0,
          "event_big": -20.5, "event_top": -18.0, "bed": -31.0}
CEILING = db(-2.0)


def weighted(x, rate):
    keep = globals()["RATE"]
    try:
        globals()["RATE"] = rate
        shelf = _shelf(x, 1681.97, 0.7072, 3.9998)
        return high(shelf, 38.135, 0.5003)
    finally:
        globals()["RATE"] = keep


def _shelf(x, freq, q, gain):
    k = math.tan(math.pi * freq / RATE)
    vh = 10 ** (gain / 20)
    vb = vh ** 0.4996667741545416
    a0 = 1 + k / q + k * k
    return biquad(x, (vh + vb * k / q + k * k) / a0, 2 * (k * k - vh) / a0,
                  (vh - vb * k / q + k * k) / a0, 2 * (k * k - 1) / a0, (1 - k / q + k * k) / a0)


def loudness(channels, rate, window=0.3):
    size, hop = int(window * rate), int(window * rate / 4)
    total = None
    for c in channels:
        power = [v * v for v in weighted(c, rate)]
        power += [0.0] * max(0, size - len(power))
        run = [0.0]
        for v in power:
            run.append(run[-1] + v)
        line = [run[i + size] - run[i] for i in range(0, len(power) - size + 1, hop)]
        total = line if total is None else [a + b for a, b in zip(total, line)]
    # A mono file is played on both sides.
    return -0.691 + 10 * math.log10(max(total) / size * (2 if len(channels) == 1 else 1) + 1e-12)


def finish(mix, group, kind):
    mono = kind == "pcm"
    channels = [[0.5 * (a + b) for a, b in zip(*mix.pair())]] if mono else list(mix.pair())
    looping = kind == "loop"
    # Small loudspeakers give nothing below about 150 Hz, so the weight has to sit above that.
    if mono:
        channels = [shape("bell", high(c, 120), 330, 0.7, 7.0) for c in channels]
    else:
        channels = [shape("bell", c, 52, 0.5, -8.0) for c in channels]
    if not looping:
        channels = [high(c, 32) for c in channels]
        peak = max(max(map(abs, c)) for c in channels)
        last = max(max((i for i, v in enumerate(c) if abs(v) > peak * 0.0012), default=0) for c in channels)
        channels = [fade(c[:last + 1], 0.0015, min(0.25, last / RATE / 4)) for c in channels]
    else:  # Run the filter once around first so that its state matches at the seam.
        channels = [high(c + c, 28)[len(c):] for c in channels]
    rate = {"pcm": 44100, "adpcm": 32000, "loop": 22050}[kind]
    if looping:
        turn = [decimate(c[-2205:] + c + c[:2205], rate) for c in channels]
        n = len(channels[0]) * rate // RATE
        channels = [c[2205 * rate // RATE:][:n] for c in turn]
    else:
        channels = [decimate(c, rate) for c in channels]
    gain = db(LEVELS[group] - loudness(channels, rate))
    for _ in range(4):  # Round off the few peaks that would pass the ceiling.
        shaped = [[v * gain if abs(v * gain) < CEILING * 0.7 else
                   math.copysign(CEILING * (0.7 + 0.3 * math.tanh((abs(v * gain) / CEILING - 0.7) / 0.3)), v)
                   for v in c] for c in channels]
        gain *= db(LEVELS[group] - loudness(shaped, rate))
    shaped = [[v * gain if abs(v * gain) < CEILING * 0.7 else
               math.copysign(CEILING * (0.7 + 0.3 * math.tanh((abs(v * gain) / CEILING - 0.7) / 0.3)), v)
               for v in c] for c in channels]
    return [[round(v * 32767) for v in c] for c in shaped], rate


def build_one(task):
    name, take, folder = task
    global SOURCES
    SOURCES = Path(folder)
    USED.clear()
    group, kind, takes, make = CUES[name]
    rng = random.Random(f"{name}/{take}")
    channels, rate = finish(make(rng, take), group, kind)
    data = pcm(channels, rate) if kind == "pcm" else adpcm(channels, rate)
    file = f"{name}.wav" if takes == 1 else f"{name}_{take + 1}.wav"
    hashes = {used: hashlib.sha256(source_file(used).read_bytes()).hexdigest() for used in sorted(USED)}
    return name, take, file, data, hashes


def build(folder, only, jobs):
    if ROOT in folder.resolve().parents or folder.resolve() == ROOT:
        sys.exit("Keep the source recordings outside the repository.")
    names = only or list(CUES)
    tasks = [(n, t, str(folder)) for n in names for t in range(CUES[n][2])]
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / "manifest.json"
    old = json.loads(path.read_text()) if path.exists() and only else {"sounds": [], "recordings": []}
    recordings = {r["id"]: r for r in old["recordings"]}
    sounds = {s["file"]: s for s in old["sounds"]}
    with ProcessPoolExecutor(jobs) as pool:
        for name, take, file, data, hashes in pool.map(build_one, tasks):
            (OUT / file).write_bytes(data)
            group, kind, _, make = CUES[name]
            sounds[file] = {
                "file": file, "cue": name, "group": group, "description": make.__doc__,
                "sha256": hashlib.sha256(data).hexdigest(), "bytes": len(data),
                "recordings": sorted(hashes), "license": "CC0-1.0"}
            for used, digest in hashes.items():
                library = used.split(":", 1)[0]
                recordings[used] = {"id": used, "library": library, "url": url_of(used), "sha256": digest}
            print(f"{file}: {len(data) / 1000:.0f} kB")
    needed = {used for s in sounds.values() for used in s["recordings"]}
    manifest = {
        "schema": 1,
        "about": "Sound files of the desktop game. Built by scripts/build_sounds.py from the recordings below; "
                 "paper, pens, crowds and rumble are synthesised by that script.",
        "processing": "Cut at the attack, moved in pitch, filtered, mixed, placed in a synthetic room, brought to "
                      "the loudness of its group and written as 16-bit PCM or IMA ADPCM. The function named after "
                      "each cue in the script holds its exact recipe.",
        "libraries": [{"id": k, "title": v["title"], "creator": v["creator"],
                       "url": f"https://github.com/{v['repository']}", "commit": v["commit"],
                       "license": "CC0-1.0",
                       "license_url": f"https://github.com/{v['repository']}/blob/{v['commit']}/{v['license_file']}",
                       "retrieved": "2026-12-22"}
                      for k, v in LIBRARIES.items()],
        "recordings": [recordings[k] for k in sorted(needed)],
        "sounds": [sounds[k] for k in sorted(sounds)],
    }
    path.write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8")
    print(f"{len(sounds)} files, {sum(s['bytes'] for s in sounds.values()) / 1e6:.2f} MB")


def measure(data):
    channels, rate = decode(data)
    flat = [v / 32768 for c in channels for v in c]
    peak, mean = max(map(abs, flat)), sum(flat) / len(flat)
    edge = max(abs(c[i]) for c in channels for i in (0, -1)) / 32768
    seam = max(abs(c[0] - c[-1]) for c in channels) / 32768
    return {"seconds": len(channels[0]) / rate, "rate": rate, "channels": len(channels),
            "peak_db": 20 * math.log10(peak), "loudness": loudness([[v / 32768 for v in c] for c in channels], rate),
            "dc": mean, "edge": edge, "seam": seam}


def validate():
    """The folder holds exactly the files in the manifest, each with a known origin."""
    manifest = json.loads((OUT / "manifest.json").read_text())
    known, faults = {r["id"] for r in manifest["recordings"]}, []
    for sound in manifest["sounds"]:
        file = OUT / sound["file"]
        if not file.exists() or hashlib.sha256(file.read_bytes()).hexdigest() != sound["sha256"]:
            faults.append(f"{sound['file']}: not the file in the manifest")
        if not known.issuperset(sound["recordings"]) or not sound["license"]:
            faults.append(f"{sound['file']}: origin not recorded")
    if {p.name for p in OUT.glob("*.wav")} != {s["file"] for s in manifest["sounds"]}:
        faults.append("the folder and the manifest list different files")
    if faults:
        sys.exit("\n".join(faults))
    return manifest


def check():
    """The files are valid and keep to the levels of their group."""
    manifest = validate()
    faults, total = [], 0
    for sound in manifest["sounds"]:
        data = (OUT / sound["file"]).read_bytes()
        total += len(data)
        m, group = measure(data), sound["group"]
        print(f"{sound['file']:20} {m['seconds']:5.2f} s {m['rate']} Hz x{m['channels']}  peak {m['peak_db']:6.1f} dB  "
              f"loudness {m['loudness']:6.1f}  offset {m['dc']:+.5f}  edges {m['edge']:.5f}")
        if m["peak_db"] > -1 or abs(m["dc"]) > 0.001:
            faults.append(f"{sound['file']}: clipping or a constant offset")
        if abs(m["loudness"] - LEVELS[group]) > 1.0:
            faults.append(f"{sound['file']}: loudness {m['loudness']:.1f}, group {group} is {LEVELS[group]}")
        if (m["seam"] if group == "bed" else m["edge"]) > 0.01:
            faults.append(f"{sound['file']}: a click at the start, the end or the seam")
    print(f"{len(manifest['sounds'])} files, {total / 1e6:.2f} MB")
    if faults:
        sys.exit("\n".join(faults))


def preview(folder):
    """One WAV with every sound in turn, and a list of when each starts."""
    folder.mkdir(parents=True, exist_ok=True)
    manifest = json.loads((OUT / "manifest.json").read_text())
    sounds = {s["file"]: s for s in manifest["sounds"]}
    left, right, lines = [], [], []
    for name, (group, kind, takes, _) in CUES.items():
        for take in range(takes):
            file = f"{name}.wav" if takes == 1 else f"{name}_{take + 1}.wav"
            channels, rate = decode((OUT / file).read_bytes())
            sides = [resample(c, rate / RATE) for c in (channels[0], channels[-1])]
            at = len(left) / RATE
            lines.append(f"{int(at // 60)}:{at % 60:04.1f}  {file:18} {sounds[file]['description']}")
            gap = [0.0] * int((0.7 if kind == "pcm" else 1.2) * RATE)
            left += sides[0] + gap
            right += sides[1] + gap
    out = array.array("h", [0]) * (2 * len(left))
    out[0::2] = array.array("h", [max(-32768, min(32767, round(v))) for v in left])
    out[1::2] = array.array("h", [max(-32768, min(32767, round(v))) for v in right])
    with wave.open(str(folder / "all-sounds.wav"), "wb") as file:
        file.setnchannels(2)
        file.setsampwidth(2)
        file.setframerate(RATE)
        file.writeframes(out.tobytes())
    (folder / "all-sounds.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--sources", type=Path, help="folder for the source recordings, outside the repository")
    parser.add_argument("--only", nargs="+", choices=list(CUES), help="build just these sounds")
    parser.add_argument("--jobs", type=int, default=2)
    parser.add_argument("--validate", action="store_true", help="compare the files with the manifest")
    parser.add_argument("--check", action="store_true", help="also measure peaks, loudness, offsets and edges")
    parser.add_argument("--preview", type=Path, help="write one file with every sound in turn")
    options = parser.parse_args()
    if options.sources:
        build(options.sources, options.only, options.jobs)
    if options.validate:
        print(f"{len(validate()['sounds'])} sound files match their manifest")
    if options.check:
        check()
    if options.preview:
        preview(options.preview)
