import os
import platform
import re
import subprocess
import sys
import time
from pathlib import Path

KEPT = Path(sys.argv[1])
LOOKS = os.environ.get("USTA_LOOKS", "black light graphite contrast dala kiiz").split()
ROUNDS = int(os.environ.get("USTA_ROUNDS", "2"))
WORSE = 1.10
IN_EVERY_LOOK = ["a_full_overview", "a_long_timeline", "a_large_review"]
ONCE = ["a_key_in_a_long_file", "fifty_thousand_files", "a_change_across", "idle::"]
LINE = re.compile(r"^PERF (\S+) frames=\d+ median_ms=(\S+) p95_ms=(\S+) max_ms=(\S+)", re.M)


def said_by(name, tests, look):
    program = KEPT / f"perf-{name}"
    words = [program, *tests, "--ignored", "--nocapture", "--test-threads=1"]
    told = {**os.environ, "USTA_MEASURED_LOOK": look}
    ran = subprocess.run(words, env=told, capture_output=True, text=True)
    with open(KEPT / "frames.log", "a") as log:
        log.write(f"== {name} {look} {' '.join(tests)}: {ran.returncode}\n{ran.stdout}{ran.stderr}\n")
    fell = re.findall(r"^test (\S+) \.\.\. FAILED|^    (\S+::\S+)$", ran.stdout, re.M)
    return LINE.findall(ran.stdout), {first or second for first, second in fell}


class Best:
    def __init__(self):
        self.of = {}

    def hears(self, name, look, lines):
        for scenario, *times in lines:
            key = (scenario, look, name)
            times = tuple(float(told) for told in times)
            self.of[key] = min(self.of.get(key, times), times)


def table(best):
    rows, worse = [], []
    for scenario, look in sorted({key[:2] for key in best.of}):
        was = best.of.get((scenario, look, "before"))
        now = best.of.get((scenario, look, "now"))
        if not now:
            continue
        share = now[0] / was[0] if was and was[0] else None
        if share and share > WORSE:
            worse.append(f"{scenario} in {look}: {share - 1:+.0%}")
        said = f"{share - 1:+.0%}" if share else ""
        old = f"{was[0]:.2f} / {was[1]:.2f}" if was else "-"
        rows.append(f"| {scenario} | {look} | {old} | {now[0]:.2f} / {now[1]:.2f} | {said} |")
    return rows, worse


def main():
    (KEPT / "frames.log").unlink(missing_ok=True)
    begun, best, fell = time.monotonic(), Best(), set()
    names = [name for name in ("before", "now") if (KEPT / f"perf-{name}").exists()]
    if "now" not in names:
        sys.exit("FAILED: nothing is built, run measure.sh build first")
    for round in range(ROUNDS):
        for look in LOOKS:
            for name in names if round % 2 == 0 else reversed(names):
                lines, failed = said_by(name, IN_EVERY_LOOK, look)
                best.hears(name, look, lines)
                fell |= failed if name == "now" else set()
    for name in names:
        lines, failed = said_by(name, ONCE, LOOKS[0])
        best.hears(name, LOOKS[0], lines)
        fell |= failed if name == "now" else set()
    rows, worse = table(best)
    before = KEPT / "before.txt"
    against = before.read_text().strip() if before.exists() else "nothing"
    told = [
        f"CPU time of one frame in ms, median / p95, the quieter of {ROUNDS} rounds, "
        f"macOS {platform.mac_ver()[0]}, {time.monotonic() - begun:.0f} s in all",
        "",
        f"| Scenario | Look | {against} | now | median |",
        "| - | - | - | - | - |",
        *rows,
        "",
        f"More than {WORSE - 1:.0%} slower at the median: {'; '.join(worse) or 'nothing'}.",
        f"Over a limit of their own: {', '.join(sorted(fell)) or 'nothing'}.",
    ]
    (KEPT / "frames.md").write_text("\n".join(told) + "\n")
    print("\n".join(told))
    sys.exit(1 if fell else 0)


main()
