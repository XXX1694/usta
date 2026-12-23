import os
import plistlib
import struct
import sys
from pathlib import Path

VOLUME = "Usta"
PICTURE = ".background/window.tiff"
WINDOW = (900, 540)
TITLE_BAR = 28
PLACE = (240, 160)
APP = (446, 392)
FOLDER = (764, 392)
ICON_SIZE = 128
TEXT_SIZE = 13
MAC_EPOCH = 2082844800
SPACE = 31
CUSTOM_ICON = 0x0400


def pascal(text: str, room: int) -> bytes:
    raw = text.encode("utf-8")[:room]
    return bytes([len(raw)]) + raw.ljust(room, b"\0")


def tagged(tag: int, value: bytes) -> bytes:
    return struct.pack(">HH", tag, len(value)) + value + b"\0" * (len(value) % 2)


def wide(text: str) -> bytes:
    return struct.pack(">H", len(text)) + text.encode("utf-16-be")


def born(path: Path) -> int:
    return int(os.stat(path).st_birthtime) + MAC_EPOCH


def alias(root: Path) -> bytes:
    target = root / PICTURE
    folder = target.parent
    body = struct.pack(">H", 0)
    body += pascal(VOLUME, 27) + struct.pack(">I2sH", born(root), b"H+", 5)
    body += struct.pack(">I", os.stat(folder).st_ino) + pascal(target.name, 63)
    body += struct.pack(">II4s4s", os.stat(target).st_ino, born(target), b"\0" * 4, b"\0" * 4)
    body += struct.pack(">hhI2s10s", -1, -1, 0, b"\0" * 2, b"\0" * 10)
    body += tagged(0, folder.name.encode())
    body += tagged(1, struct.pack(">I", os.stat(folder).st_ino))
    body += tagged(2, f"{VOLUME}:{folder.name}:\0{target.name}".encode())
    body += tagged(14, wide(target.name))
    body += tagged(15, wide(VOLUME))
    body += tagged(18, f"/{PICTURE}".encode())
    body += tagged(19, f"/Volumes/{VOLUME}".encode())
    body += struct.pack(">HH", 0xFFFF, 0)
    return b"\0" * 4 + struct.pack(">HH", len(body) + 8, 2) + body


def record(name: str, code: bytes, kind: bytes, value: bytes) -> bytes:
    return struct.pack(">I", len(name)) + name.encode("utf-16-be") + code + kind + value


def blob(value: bytes) -> bytes:
    return struct.pack(">I", len(value)) + value


def packed(values: dict) -> bytes:
    return blob(plistlib.dumps(values, fmt=plistlib.FMT_BINARY))


def place(spot: tuple[int, int]) -> bytes:
    return blob(struct.pack(">IIII", *spot, 0xFFFFFFFF, 0xFFFF0000))


def window() -> bytes:
    hidden = ("ShowStatusBar", "ShowToolbar", "ShowPathbar", "ShowSidebar", "ShowTabView", "ContainerShowSidebar", "PreviewPaneVisibility")
    bounds = f"{{{{{PLACE[0]}, {PLACE[1]}}}, {{{WINDOW[0]}, {WINDOW[1] + TITLE_BAR}}}}}"
    return packed(dict.fromkeys(hidden, False) | {"WindowBounds": bounds, "SidebarWidth": 180})


def icons(root: Path) -> bytes:
    return packed(
        {
            "viewOptionsVersion": 1,
            "backgroundType": 2,
            "backgroundImageAlias": alias(root),
            "backgroundColorRed": 0.0,
            "backgroundColorGreen": 0.0,
            "backgroundColorBlue": 0.0,
            "gridOffsetX": 0.0,
            "gridOffsetY": 0.0,
            "gridSpacing": 100.0,
            "arrangeBy": "none",
            "showIconPreview": True,
            "showItemInfo": False,
            "labelOnBottom": True,
            "textSize": float(TEXT_SIZE),
            "iconSize": float(ICON_SIZE),
            "scrollPositionX": 0.0,
            "scrollPositionY": 0.0,
        }
    )


def store(records: list[bytes]) -> bytes:
    leaf = struct.pack(">II", 0, len(records)) + b"".join(records)
    leaf_width = max(12, (len(leaf) - 1).bit_length())
    leaf_at, tree_at, root_at, root_width = 1 << leaf_width, 32, 2048, 11
    blocks = [root_at | root_width, tree_at | 5, leaf_at | leaf_width]
    free = {width: [1 << width] for width in range(6, SPACE)}
    for width in (root_width, leaf_width):
        free[width] = []
    root = struct.pack(">II", len(blocks), 0) + b"".join(struct.pack(">I", block) for block in blocks + [0] * (256 - len(blocks)))
    root += struct.pack(">I", 1) + b"\x04DSDB" + struct.pack(">I", 1)
    for width in range(32):
        spots = free.get(width, [])
        root += struct.pack(">I", len(spots)) + b"".join(struct.pack(">I", spot) for spot in spots)
    tree = struct.pack(">IIIII", 2, 0, len(records), 1, 0x1000)
    space = bytearray(leaf_at + (1 << leaf_width))
    space[0:16] = b"Bud1" + struct.pack(">III", root_at, 1 << root_width, root_at)
    space[tree_at : tree_at + len(tree)] = tree
    space[root_at : root_at + len(root)] = root
    space[leaf_at : leaf_at + len(leaf)] = leaf
    return struct.pack(">I", 1) + bytes(space)


def arrange(root: Path) -> None:
    records = [
        record(".", b"bwsp", b"blob", window()),
        record(".", b"icvl", b"type", b"icnv"),
        record(".", b"icvp", b"blob", icons(root)),
        record(".", b"vSrn", b"long", struct.pack(">I", 1)),
        record("Applications", b"Iloc", b"blob", place(FOLDER)),
        record("Usta.app", b"Iloc", b"blob", place(APP)),
    ]
    (root / ".DS_Store").write_bytes(store(records))


def finder_info() -> str:
    return (b"\0" * 8 + struct.pack(">H", CUSTOM_ICON) + b"\0" * 22).hex()


if __name__ == "__main__":
    volume = Path(sys.argv[1])
    arrange(volume)
    print(finder_info())
