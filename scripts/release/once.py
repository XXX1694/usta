import sys
from pathlib import Path

LEAST = 32 * 1024


def main() -> int:
    if len(sys.argv) < 3:
        print("usage: once.py <program> <crates>", file=sys.stderr)
        return 2
    program = Path(sys.argv[1]).read_bytes()
    twice = []
    for folder in sorted(Path(sys.argv[2]).glob("*/assets")):
        for file in sorted(folder.rglob("*")):
            if not file.is_file() or file.stat().st_size < LEAST:
                continue
            held = program.count(file.read_bytes())
            if held > 1:
                twice.append(f"{file.relative_to(sys.argv[2])} stands {held} times in {Path(sys.argv[1]).name}")
    for line in twice:
        print(line, file=sys.stderr)
    if twice:
        print("a file that a function embeds is copied by every place that calls it: hold it in a static", file=sys.stderr)
    return 1 if twice else 0


sys.exit(main())
