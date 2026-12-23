import subprocess
import sys
from pathlib import Path

import numpy as np

from dombra import lead

RATE = 48_000
LENGTH = 40.0
DROP, PAUSE, PEAK, FACTS, CLOSE = 6.0, 22.0, 26.0, 29.0, 34.0
LATE = 0.028
RNG = np.random.default_rng(1694)


def load(path):
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", str(path), "-f", "f32le", "-ac", "2", "-ar", str(RATE), "-"],
        check=True,
        capture_output=True,
    ).stdout
    return np.frombuffer(raw, np.float32).reshape(-1, 2).astype(np.float64)


def save(path, sound):
    subprocess.run(
        ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ac", "2", "-ar", str(RATE), "-i", "-", "-c:a", "pcm_s24le", str(path)],
        input=sound.astype(np.float32).tobytes(),
        check=True,
    )


def count(seconds):
    return int(round(seconds * RATE))


def cut(sound, start, end, into=0.004, out=0.02):
    part = sound[max(0, count(start)) : count(end)].copy()
    rise, fall = count(into), count(out)
    part[:rise] *= np.linspace(0, 1, rise)[:, None]
    part[-fall:] *= np.linspace(1, 0, fall)[:, None]
    return part


def place(track, sound, at, gain=1.0):
    start = count(at)
    end = min(len(track), start + len(sound))
    track[start:end] += sound[: end - start] * gain


def shape(sound, curve):
    bins = np.fft.rfftfreq(len(sound), 1 / RATE)
    gain = 10 ** (curve(np.maximum(bins, 1)) / 20)
    return np.fft.irfft(np.fft.rfft(sound, axis=0) * gain[:, None], len(sound), axis=0)


def shelf(bins, corner, gain):
    return gain / (1 + (corner / bins) ** 3)


def bell(bins, middle, gain, width):
    return gain * np.exp(-((np.log2(bins / middle) / width) ** 2))


def below(bins, corner, slope):
    return -slope * np.maximum(0, np.log2(corner / bins))


def above(bins, corner, slope):
    return -slope * np.maximum(0, np.log2(bins / corner))


def hall(seconds, dark):
    size = count(seconds)
    time = np.arange(size) / RATE
    noise = RNG.normal(0, 1, (size, 2)) * np.exp(-6.9 * time / seconds)[:, None]
    noise[: count(0.028)] = 0
    room = shape(noise, lambda bins: below(bins, 320, 9) + above(bins, dark, 7))
    return room / np.sqrt((room**2).sum(axis=0).mean())


def through(sound, room):
    size = len(sound) + len(room)
    fast = 2 ** int(np.ceil(np.log2(size)))
    return np.fft.irfft(np.fft.rfft(sound, fast, axis=0) * np.fft.rfft(room, fast, axis=0), fast, axis=0)[:size]


def fall(seconds, start, end):
    time = np.arange(count(seconds)) / RATE
    sweep = end + (start - end) * np.exp(-time * 5)
    tone = np.sin(2 * np.pi * np.cumsum(sweep) / RATE) * np.exp(-time * 2.6) * np.minimum(1, time / 0.004)
    return np.stack([tone, tone], axis=1)


def rise(seconds):
    size = count(seconds)
    share = np.linspace(0, 1, size)
    noise = RNG.normal(0, 1, (size, 2))
    thin = shape(noise, lambda bins: below(bins, 2600, 9) + above(bins, 9000, 6))
    wide = shape(noise, lambda bins: below(bins, 500, 9) + above(bins, 2600, 6))
    swell = (thin * share[:, None] + wide * (1 - share)[:, None]) * (share**2.6)[:, None]
    swell[-count(0.012) :] *= np.linspace(1, 0, count(0.012))[:, None]
    return swell / np.abs(swell).max()


def limited(sound, ceiling):
    peak = np.abs(sound).max(axis=1)
    ahead = count(0.004)
    padded = np.concatenate([peak, np.zeros(ahead)])
    held = np.lib.stride_tricks.sliding_window_view(padded, ahead + 1).max(axis=1)
    need = np.minimum(1, ceiling / np.maximum(held, 1e-9))
    gain = np.empty_like(need)
    back = np.exp(-1 / (0.09 * RATE))
    level = 1.0
    for index, wanted in enumerate(need):
        level = wanted if wanted < level else wanted + (level - wanted) * back
        gain[index] = level
    smooth = np.convolve(gain, np.ones(ahead) / ahead, "same")
    return np.clip(sound * np.minimum(smooth, 1)[:, None], -ceiling, ceiling)


def bars(music, start, end, into=0.004, out=0.012):
    return cut(music, start + LATE, end + LATE, into, out)


def solo(music, start, end):
    return shape(bars(music, start, end, 0.01, 0.06), lambda bins: bell(bins, 2200, 2.5, 1.2))


def tail(music, room, start, end, seconds):
    wash = through(bars(music, start, end, 0.02, 0.2), room)[: count(seconds)]
    return wash * np.linspace(1, 0, len(wash))[:, None] ** 1.4


def score(music, room):
    track = np.zeros((count(LENGTH), 2))
    place(track, solo(music, 0.0, DROP), 0, 1.25)
    place(track, bars(music, 8.0, 24.0), DROP)
    place(track, tail(music, room, 23.0, 24.0, 3.4), PAUSE - 0.02, 0.05)
    place(track, solo(music, 4.0, 7.9), PAUSE, 1.25)
    place(track, bars(music, 16.0, 17.0), PEAK)
    place(track, bars(music, 32.0, 39.0), PEAK + 1.0)
    place(track, bars(music, 39.0, 41.9, 0.004, 0.8), CLOSE)
    place(track, tail(music, room, 38.6, 39.6, 4.4), CLOSE, 0.07)
    last = solo(music, 0.0, 4.4)
    last *= np.interp(np.arange(len(last)) / RATE, [0, 1.4, 3.0, 4.4], [0, 1, 0.8, 0])[:, None] ** 1.4
    place(track, last, CLOSE + 1.5, 1.6)
    track = shape(track, lambda bins: bell(bins, 1900, -2.0, 0.9))
    voice = shape(lead(len(track)), lambda bins: below(bins, 190, 9) + bell(bins, 2600, 2.0, 1.0))
    far = through(voice, room)[: len(track)]
    track += voice * 0.72 + far * 0.07
    crash = shape(bars(music, 16.0, 17.4, 0.002, 1.0), lambda bins: below(bins, 1400, 12))
    for at, gain in ((PEAK, 0.5), (FACTS, 0.75)):
        place(track, crash, at, gain)
    for at, gain in ((DROP, 0.34), (PEAK, 0.36), (FACTS, 0.26), (CLOSE, 0.5)):
        place(track, fall(1.9, 92, 36), at, gain)
    for at, seconds, gain in ((DROP, 1.5, 0.1), (PEAK, 2.0, 0.13)):
        place(track, rise(seconds), at - seconds, gain)
    track = shape(track, lambda bins: below(bins, 28, 12) + bell(bins, 240, -1.5, 0.9) + bell(bins, 3400, 2.0, 1.1) + shelf(bins, 7500, 3.5))
    edge = count(0.3)
    track[-edge:] *= np.linspace(1, 0, edge)[:, None]
    return limited(track * 0.8, 0.89)


def scream(hawk, start, end, slower):
    part = cut(hawk, start, end, 0.01, 0.06)
    steps = np.arange(0, len(part) - 1, slower)
    part = np.stack([np.interp(steps, np.arange(len(part)), part[:, side]) for side in (0, 1)], axis=1)
    part = shape(part, lambda bins: below(bins, 700, 12) + bell(bins, 4200, -5.0, 0.9) + above(bins, 7000, 5))
    return part / np.abs(part).max()


def cry(calls, room, wet, seconds):
    dry = np.zeros((count(seconds), 2))
    for at, call, gain in calls:
        place(dry, call, at, gain)
    echo = np.zeros_like(dry)
    place(echo, dry[:, ::-1], 0.31, 0.2)
    place(echo, dry, 0.62, 0.09)
    far = through(dry + echo * 1.6, room)[: len(dry)]
    mixed = dry + echo + far * wet / np.abs(far).max()
    mixed[-count(0.5) :] *= np.linspace(1, 0, count(0.5))[:, None]
    return mixed / np.abs(mixed).max() * 0.9


def main(source, target):
    room = hall(3.2, 5200)
    hawk = load(source / "hawk.mp3")
    save(target / "score.wav", score(load(source / "music.mp3"), room))
    first = scream(hawk, 18.07, 18.80, 0.88)
    second = scream(hawk, 24.51, 25.14, 0.88)
    third = scream(hawk, 25.99, 26.72, 0.86)
    save(target / "cry-far.wav", cry([(0, first, 0.8)], room, 1.15, 4.2))
    save(target / "cry-near.wav", cry([(0, third, 1.0), (1.18, second, 0.5)], room, 0.85, 5.2))
    save(target / "sweep-soft.wav", load(source / "soft.mp3") * 2.6)
    save(target / "sweep-deep.wav", load(source / "deep.mp3"))


main(Path(sys.argv[1]), Path(sys.argv[2]))
