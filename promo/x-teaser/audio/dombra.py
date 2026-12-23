import numpy as np

RATE = 48_000
BEAT = 0.5
RNG = np.random.default_rng(1694)

SEMITONES = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def pitch(name):
    letter, octave = name[0], int(name[-1])
    shift = name.count("#") - name.count("b")
    midi = 12 * (octave + 1) + SEMITONES[letter] + shift
    return 440.0 * 2 ** ((midi - 69) / 12)


def seconds(count):
    return np.arange(int(count * RATE)) / RATE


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


GALLOP = [(0.0, "down", 1.0), (0.5, "down", 0.6), (0.75, "up", 0.5)]
CALM = [(0.0, "down", 1.0)]

THEME = ["D4", "F4", "A4", "G4", "F4", "E4", "D4", "C4", "D4", "F4", "A4", "C5", "A4", "G4", "F4", "D4"]
RISE = ["A4", "C5", "D5", "C5", "A4", "G4", "A4", "F4", "A4", "C5", "D5", "F5", "E5", "C5", "D5", "D5"]


def ride(track, notes, start, gain, length=0.8):
    for index, note in enumerate(notes):
        for step, (offset, stroke, force) in enumerate(GALLOP):
            human = RNG.normal(0, 0.002)
            accent = 1.0 if index % 4 == 0 else 0.84
            sound = strum(note, "D4", length, stroke, (index * 3 + step) % 4)
            place(track, sound, max(0, start + (index + offset) * BEAT + human), gain * force * accent, 0.1)


def ring(track, notes, gain, length=2.6):
    for at, note in notes:
        place(track, strum(note, "D4", length, "down", 1), at, gain, 0.1)


def lead(size):
    track = np.zeros((size, 2))
    ring(track, [(0.0, "D4"), (1.0, "F4"), (1.5, "A4"), (2.5, "G4"), (3.0, "F4"), (4.0, "D4"), (4.5, "C4"), (5.0, "D4")], 0.5)
    ride(track, THEME, 6.0, 0.36)
    ride(track, RISE, 14.0, 0.5)
    ring(track, [(22.0, "A4"), (23.0, "C5"), (23.5, "D5"), (24.5, "A4"), (25.0, "G4"), (25.5, "F4")], 0.55)
    ride(track, RISE, 26.0, 0.58)
    ring(track, [(34.0, "D5"), (35.5, "A4"), (36.5, "F4"), (37.0, "G4"), (37.5, "D4")], 0.55, 3.2)
    return track
