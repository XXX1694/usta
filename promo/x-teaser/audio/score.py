import sys
import wave

import numpy as np

RATE = 48_000
BEAT = 0.5
BARS = 20
LENGTH = BARS * 4 * BEAT
TAIL = 1.5
RNG = np.random.default_rng(1694)

DROP = 12
BOARD = 28
HOME = 44
FACTS = 52
CLOSE = 68

SEMITONES = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def pitch(name):
    letter, octave = name[0], int(name[-1])
    shift = name.count("#") - name.count("b")
    midi = 12 * (octave + 1) + SEMITONES[letter] + shift
    return 440.0 * 2 ** ((midi - 69) / 12)


def seconds(count):
    return np.arange(int(count * RATE)) / RATE


def canvas():
    return np.zeros((int((LENGTH + TAIL) * RATE), 2))


def place(track, sound, at, gain=1.0, pan=0.0):
    start = int(at * RATE)
    if start >= len(track):
        return
    end = min(len(track), start + len(sound))
    part = sound[: end - start]
    left = np.cos((pan + 1) * np.pi / 4) * np.sqrt(2)
    right = np.sin((pan + 1) * np.pi / 4) * np.sqrt(2)
    track[start:end, 0] += part * gain * left
    track[start:end, 1] += part * gain * right


def spectrum_filter(sound, curve):
    size = len(sound)
    bins = np.fft.rfftfreq(size, 1 / RATE)
    return np.fft.irfft(np.fft.rfft(sound) * curve(bins), size)


def low(cut, order=2):
    return lambda bins: 1 / np.sqrt(1 + (bins / cut) ** (2 * order))


def high(cut, order=2):
    return lambda bins: 1 - 1 / np.sqrt(1 + (bins / cut) ** (2 * order))


def convolve(sound, response):
    size = len(sound) + len(response) - 1
    fast = 2 ** int(np.ceil(np.log2(size)))
    mixed = np.fft.irfft(np.fft.rfft(sound, fast) * np.fft.rfft(response, fast), fast)
    return mixed[: len(sound)]


def string(frequency, length, brightness, decay):
    period = int(RATE / frequency - 0.5)
    count = int(length * RATE * 1.02) + period * 2
    noise = RNG.uniform(-1, 1, period)
    smooth = int(1 + (1 - brightness) * 8)
    noise = np.convolve(np.tile(noise, 3), np.ones(smooth) / smooth, "same")[period : 2 * period]
    pick = max(1, int(period * 0.17))
    noise = noise - np.roll(noise, pick)
    out = np.zeros(count + period)
    out[:period] = noise
    loss = 10 ** (-3 * period / RATE / decay)
    position = period
    while position < count:
        block = min(period, count - position)
        behind = out[position - period : position - period + block]
        earlier = out[position - period - 1 : position - period - 1 + block] if position > period else np.concatenate([[out[period - 1]], out[: block - 1]])
        out[position : position + block] = loss * 0.5 * (behind + earlier)
        position += block
    actual = RATE / (period + 0.5)
    wanted = np.arange(int(length * RATE)) * frequency / actual
    note = np.interp(wanted, np.arange(len(out)), out)
    fade = np.minimum(1, (len(note) - np.arange(len(note))) / (0.02 * RATE))
    return note * fade


def body():
    time = seconds(0.09)
    modes = [(176, 0.9, 38), (263, 0.75, 45), (415, 0.8, 55), (690, 0.5, 80), (1180, 0.35, 110), (2350, 0.2, 170)]
    response = sum(level * np.sin(2 * np.pi * mode * time) * np.exp(-rate * time) for mode, level, rate in modes)
    response *= 0.05
    response[0] += 1.0
    return response


BODY = body()
CACHE = {}


def strum(high_note, low_note, length, stroke, take):
    key = (high_note, low_note, length, stroke, take)
    if key not in CACHE:
        lag = int(0.007 * RATE)
        brightness = 0.72 if stroke == "down" else 0.5
        first = string(pitch(high_note), length, brightness, 1.5)
        second = string(pitch(low_note), length, brightness * 0.85, 1.9)
        sound = np.zeros(len(first) + lag)
        order = (second, first) if stroke == "down" else (first, second)
        sound[: len(first)] += order[0] * 0.9
        sound[lag : lag + len(first)] += order[1]
        nail = RNG.normal(0, 1, int(0.012 * RATE)) * np.exp(-np.linspace(0, 7, int(0.012 * RATE)))
        sound[: len(nail)] += nail * 0.16
        sound = convolve(sound, BODY)
        sound = spectrum_filter(sound, lambda bins: high(110)(bins) * low(6500, 1)(bins))
        CACHE[key] = sound / np.max(np.abs(sound))
    return CACHE[key]


GALLOP = [(0.0, "down", 1.0), (0.5, "down", 0.66), (0.75, "up", 0.52)]

VERSE = ["A3", "A3", "C4", "A3", "G3", "G3", "A3", "F3", "D4", "D4", "C4", "A3", "G3", "F3", "G3", "A3"]
RISE = ["D4", "D4", "F4", "D4", "C4", "C4", "D4", "A3", "D4", "F4", "G4", "F4", "D4", "C4", "D4", "D4"]
DRONES = {"A3": "D3", "C4": "D3", "D4": "D3", "F4": "D3", "G4": "G3", "G3": "D3", "F3": "D3", "E4": "D3"}


def dombra():
    track = canvas()

    def phrase(notes, start, beats, gain, gallop=True, pan=-0.12):
        for index in range(beats):
            note = notes[index % len(notes)]
            pattern = GALLOP if gallop else [(0.0, "down", 1.0)]
            for step, (offset, stroke, force) in enumerate(pattern):
                take = (index * 3 + step) % 4
                human = RNG.normal(0, 0.0025)
                length = 0.9 if gallop else 1.9
                accent = 1.0 if index % 4 == 0 else 0.86
                at = max(0, (start + index + offset) * BEAT + human)
                place(track, strum(note, DRONES[note], length, stroke, take), at, gain * force * accent, pan)

    for beat, note in [(0, "D4"), (2, "A3"), (3.5, "C4"), (4, "D4"), (5, "A3")]:
        place(track, strum(note, DRONES[note], 2.4, "down", 0), beat * BEAT, 0.8, -0.1)
    phrase(VERSE, 6, DROP - 7, 0.62)
    phrase(VERSE, DROP, BOARD - DROP, 0.72)
    phrase(RISE, BOARD, HOME - BOARD, 0.72)
    for beat, note in [(HOME, "D4"), (HOME + 2, "C4"), (HOME + 4, "A3"), (HOME + 6, "G3")]:
        place(track, strum(note, DRONES[note], 2.4, "down", 1), beat * BEAT, 0.72, -0.1)
    phrase(RISE, FACTS, CLOSE - FACTS, 0.8)
    for beat, note in [(CLOSE, "D4"), (CLOSE + 2, "A3"), (CLOSE + 3.5, "C4"), (CLOSE + 4, "D4")]:
        place(track, strum(note, DRONES[note], 2.6, "down", 2), beat * BEAT, 0.85, -0.1)
    return track


def kick():
    time = seconds(0.42)
    sweep = 46 + 120 * np.exp(-time * 34)
    tone = np.sin(2 * np.pi * np.cumsum(sweep) / RATE) * np.exp(-time * 8.5)
    click = RNG.normal(0, 1, len(time)) * np.exp(-time * 420) * 0.22
    return np.tanh((tone + click) * 1.5)


def clap():
    time = seconds(0.26)
    noise = spectrum_filter(RNG.normal(0, 1, len(time)), lambda bins: high(900)(bins) * low(7000)(bins))
    shape = np.exp(-time * 22)
    for delay in (0.0, 0.011, 0.022):
        shape += np.where(time >= delay, np.exp(-(time - delay) * 160), 0) * 0.8
    sound = noise * shape
    return sound / np.max(np.abs(sound))


def hat(length, take):
    time = seconds(length)
    noise = spectrum_filter(np.random.default_rng(take).normal(0, 1, len(time)), high(7800, 3))
    sound = noise * np.exp(-time * (5.5 / length))
    return sound / np.max(np.abs(sound))


def drums():
    track = canvas()
    beat_kick, beat_clap = kick(), clap()
    short = [hat(0.05, take) for take in range(4)]
    wide = hat(0.2, 9)
    for beat in (6, 8, 10):
        place(track, beat_kick, beat * BEAT, 0.42)
    for beat in range(DROP, CLOSE):
        breathing = HOME <= beat < FACTS
        if not breathing or beat % 4 == 0:
            place(track, beat_kick, beat * BEAT, 0.5 if breathing else 0.8)
        if breathing:
            continue
        if beat % 2 == 1:
            place(track, beat_clap, beat * BEAT, 0.52, 0.05)
        place(track, wide, (beat + 0.5) * BEAT, 0.24, 0.2)
        for step, level in ((0, 0.09), (0.25, 0.14), (0.75, 0.16)):
            place(track, short[(beat + int(step * 4)) % 4], (beat + step) * BEAT, level, -0.25 if step == 0.25 else 0.3)
    for step in range(8):
        place(track, beat_clap, (FACTS - 2 + step * 0.25) * BEAT, 0.05 + step * 0.022, 0.05)
    place(track, beat_kick, CLOSE * BEAT, 1.0)
    return track


def bass():
    track = canvas()
    roots = ["D2", "D2", "A1", "C2"]
    for beat in range(DROP, CLOSE):
        if HOME <= beat < FACTS:
            continue
        root = pitch(roots[(beat // 4) % 4])
        for offset, level in ((0.25, 0.7), (0.5, 1.0), (0.75, 0.75)):
            time = seconds(0.12)
            tone = np.sin(2 * np.pi * root * time) + 0.35 * np.sin(4 * np.pi * root * time) + 0.12 * np.sin(6 * np.pi * root * time)
            shape = np.minimum(1, time / 0.004) * np.minimum(1, (0.12 - time) / 0.02)
            place(track, np.tanh(tone * 1.2) * shape, (beat + offset) * BEAT, 0.34 * level)
    return track


def pad():
    track = canvas()
    chords = [("D3", "A3", "D4"), ("D3", "A3", "F4"), ("A2", "E3", "C4"), ("C3", "G3", "E4")]
    for bar in range(BARS):
        time = seconds(4 * BEAT + 0.7)
        for index, note in enumerate(chords[bar % 4]):
            for side, detune in ((-0.7, 0.997), (0.7, 1.003)):
                phase = 2 * np.pi * pitch(note) * detune * time
                tone = sum(np.sin(phase * partial + partial) / partial**1.7 for partial in range(1, 7))
                shape = np.minimum(1, time / 0.6) * np.minimum(1, (time[-1] - time) / 0.7)
                place(track, tone * shape, bar * 4 * BEAT, 0.032, side)
    lift = np.interp(np.arange(len(track)) / RATE / BEAT, [0, 6, DROP, HOME - 1, HOME, FACTS, CLOSE, BARS * 4], [0.4, 0.8, 0.8, 0.8, 1.7, 1.2, 1.5, 0.6])
    return track * lift[:, None]


def rise(start, end, level):
    track = canvas()
    time = seconds((end - start) * BEAT)
    share = time / time[-1]
    noise = RNG.normal(0, 1, len(time))
    dark = spectrum_filter(noise, lambda bins: high(500)(bins) * low(1800)(bins))
    bright = spectrum_filter(noise, lambda bins: high(2500)(bins) * low(9000)(bins))
    sound = (dark * (1 - share) + bright * share) * share**2.4
    place(track, sound, start * BEAT, level)
    return track


def boom(at, level):
    track = canvas()
    time = seconds(1.8)
    sweep = 34 + 60 * np.exp(-time * 9)
    tone = np.sin(2 * np.pi * np.cumsum(sweep) / RATE) * np.exp(-time * 2.6)
    air = spectrum_filter(RNG.normal(0, 1, len(time)), low(900)) * np.exp(-time * 5) * 0.6
    place(track, np.tanh(tone * 1.4) + air, at * BEAT, level)
    return track


def room(track, length, level):
    time = seconds(length)
    wet = np.zeros_like(track)
    for side in range(2):
        response = np.random.default_rng(31 + side).normal(0, 1, len(time)) * np.exp(-time * 6.9 / length)
        response = spectrum_filter(response, lambda bins: high(250)(bins) * low(5200)(bins))
        response[: int(0.012 * RATE)] = 0
        response /= np.sqrt(np.sum(response**2))
        wet[:, side] = convolve(track[:, side], response)
    return track + wet * level


def duck():
    clock = np.arange(int((LENGTH + TAIL) * RATE)) / RATE / BEAT
    shape = np.ones(len(clock))
    active = ((clock >= DROP) & (clock < HOME)) | ((clock >= FACTS) & (clock < CLOSE))
    inside = clock % 1.0
    shape[active] = (0.35 + 0.65 * np.minimum(1, inside / 0.45) ** 1.5)[active]
    return shape[:, None]


def main(target):
    pump = duck()
    plucked = room(dombra(), 1.5, 0.28)
    mix = plucked * (0.55 + 0.45 * pump) * 0.62
    mix += drums() * 0.62
    mix += bass() * pump * 0.85
    mix += room(pad(), 2.4, 0.5) * pump
    mix += rise(DROP - 6, DROP, 0.13) + rise(FACTS - 4, FACTS, 0.1) + rise(BOARD - 3, BOARD, 0.06)
    mix += boom(DROP, 0.5) + boom(BOARD, 0.3) + boom(CLOSE, 0.55)
    clock = np.arange(len(mix)) / RATE
    mix *= np.interp(clock, [0, 0.01, LENGTH - 1.6, LENGTH - 0.05, LENGTH + TAIL], [0, 1, 1, 0, 0])[:, None]
    mix = np.tanh(mix / np.percentile(np.abs(mix), 99.7) * 0.8)
    mix = mix[: int(LENGTH * RATE)] * 0.86 / np.max(np.abs(mix))
    data = (mix * 32_767).astype("<i2")
    with wave.open(target, "wb") as file:
        file.setnchannels(2)
        file.setsampwidth(2)
        file.setframerate(RATE)
        file.writeframes(data.tobytes())


if __name__ == "__main__":
    main(sys.argv[1])
