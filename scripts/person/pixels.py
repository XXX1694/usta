import struct
import subprocess

NEAR = 40


def share(picture, bounds, width, colour):
    flat = picture.with_suffix(".bmp")
    words = ["sips", "-s", "format", "bmp", str(picture), "--out", str(flat)]
    subprocess.run(words, check=True, capture_output=True)
    told = flat.read_bytes()
    begins, _, wide, high, _, bits = struct.unpack_from("<IIiiHH", told, 10)
    scale, step = wide / width, bits // 8
    row = (wide * bits + 31) // 32 * 4
    wanted = [int(colour[at : at + 2], 16) for at in (5, 3, 1)]
    seen = same = 0
    for down in range(1, 40):
        for right in range(1, 40):
            x = int((bounds["x"] + bounds["width"] * right / 40) * scale)
            y = int((bounds["y"] + bounds["height"] * down / 40) * scale)
            y = abs(high) - 1 - y if high > 0 else y
            at = begins + y * row + x * step
            pixel = told[at : at + 3]
            seen += 1
            same += len(pixel) == 3 and all(abs(a - b) <= NEAR for a, b in zip(pixel, wanted))
    return same / seen


def spots(flat, many):
    told = flat.read_bytes()
    begins, _, wide, high, _, bits = struct.unpack_from("<IIiiHH", told, 10)
    row = (wide * bits + 31) // 32 * 4
    seen = []
    for down in range(many):
        for right in range(many):
            x, y = (2 * right + 1) * wide // (2 * many), (2 * down + 1) * abs(high) // (2 * many)
            at = begins + (abs(high) - 1 - y if high > 0 else y) * row + x * (bits // 8)
            seen.append(tuple(told[at : at + 3]))
    return seen
