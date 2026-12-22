import sys
import wave

import numpy as np

from score import RATE, convolve, high, low, seconds, spectrum_filter

RNG = np.random.default_rng(76)
LENGTH = 1.95
TAIL = 3.4
PITCH = [(0.0, 1750), (0.05, 2500), (0.13, 3180), (0.4, 3120), (0.8, 2860), (1.2, 2560), (1.55, 2240), (1.8, 1880), (1.95, 1560)]
LOUD = [(0.0, 0.0), (0.03, 0.55), (0.12, 1.0), (0.7, 0.95), (1.3, 0.8), (1.65, 0.5), (1.95, 0.0)]
ROUGH = [(0.0, 0.25), (0.2, 0.35), (0.9, 0.6), (1.95, 0.95)]
ECHOES = [(0.0, 1.0, 9000), (0.43, 0.34, 3600), (0.97, 0.2, 3000), (1.62, 0.1, 2600)]


def along(time, points):
    return np.interp(time, *zip(*points))


def wander(count, bottom, top):
    noise = spectrum_filter(RNG.normal(0, 1, count), lambda bins: high(bottom)(bins) * low(top)(bins))
    return noise / np.std(noise)


def cry():
    time = seconds(LENGTH)
    count = len(time)
    rough = along(time, ROUGH)
    pitch = along(time, PITCH) * (1 + 0.007 * wander(count, 4, 16) + 0.016 * rough * wander(count, 45, 170))
    turn = 2 * np.pi * np.cumsum(pitch) / RATE
    voice = sum(level * np.sin(part * turn + part) for part, level in ((1, 1.0), (2, 0.5), (3, 0.24), (4, 0.09)))
    under = 0.3 * rough * np.sin(turn / 2)
    hoarse = np.sin(turn) * wander(count, 15, 420) * 0.75 + np.sin(2 * turn) * wander(count, 15, 600) * 0.3
    flutter = 1 - 0.42 * rough * (0.5 + 0.5 * np.sin(2 * np.pi * 74 * time + 0.9 * wander(count, 5, 30)))
    sound = (voice * (1 - 0.45 * rough) + under + hoarse * rough) * flutter * along(time, LOUD)
    sound = spectrum_filter(sound, lambda bins: high(900)(bins) * low(8200)(bins) * (1 + 0.9 * np.exp(-(((bins - 2900) / 900) ** 2))))
    return sound / np.max(np.abs(sound))


def valley(sound):
    count = int((LENGTH + TAIL) * RATE)
    heard = np.zeros((count, 2))
    for index, (delay, level, cut) in enumerate(ECHOES):
        part = spectrum_filter(sound, low(cut))
        start = int(delay * RATE)
        end = min(count, start + len(part))
        lean = 0.0 if index == 0 else 0.55 * (-1) ** index
        heard[start:end, 0] += part[: end - start] * level * (1 - lean)
        heard[start:end, 1] += part[: end - start] * level * (1 + lean)
    time = seconds(2.8)
    for side in range(2):
        response = np.random.default_rng(5 + side).normal(0, 1, len(time)) * np.exp(-time * 2.6)
        response = spectrum_filter(response, lambda bins: high(500)(bins) * low(4200)(bins))
        response[: int(0.03 * RATE)] = 0
        response /= np.sqrt(np.sum(response**2))
        heard[:, side] += 0.42 * convolve(heard[:, side], response)
    fade = np.interp(np.arange(count) / RATE, [0, LENGTH + TAIL - 1.2, LENGTH + TAIL], [1, 1, 0])
    return heard * fade[:, None]


def main(target):
    heard = valley(cry())
    data = (heard / np.max(np.abs(heard)) * 0.9 * 32_767).astype("<i2")
    with wave.open(target, "wb") as file:
        file.setnchannels(2)
        file.setsampwidth(2)
        file.setframerate(RATE)
        file.writeframes(data.tobytes())


if __name__ == "__main__":
    main(sys.argv[1])
