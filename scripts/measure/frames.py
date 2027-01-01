import os
import platform
import re
import subprocess
import sys
import time
from pathlib import Path
from statistics import median

KEPT = Path(sys.argv[1])
LOOKS = os.environ.get("USTA_LOOKS", "black light graphite contrast dala kiiz").split()
ROUNDS = int(os.environ.get("USTA_ROUNDS", "2"))
WORSE = 1.10
IN_EVERY_LOOK = ["a_full_overview", "a_long_timeline", "a_large_review"]
ONCE = ["a_key_in_a_long_file", "fifty_thousand_files", "a_change_across", "idle::"]
LINE = re.compile(r"\bPERF (\S+) frames=\d+ median_ms=(\S+) p95_ms=(\S+) max_ms=(\S+)")
FELL = re.compile(r"^    (\S+::\S+)$", re.M)
SPENT = re.compile(r"(\d+)\s+instructions retired")


class Kept:
    def __init__(self):
        self.frames, self.work, self.fell, self.every = {}, {}, set(), {}

    def runs(self, name, test, look):
        words = ["/usr/bin/time", "-l", KEPT / f"perf-{name}", test]
        words += ["--ignored", "--nocapture", "--test-threads=1"]
        told = {**os.environ, "USTA_MEASURED_LOOK": look}
        ran = subprocess.run(words, env=told, capture_output=True, text=True)
        with open(KEPT / "frames.log", "a") as log:
            log.write(f"== {name} {look} {test}: {ran.returncode}\n{ran.stdout}{ran.stderr}\n")
        for scenario, *times in LINE.findall(ran.stdout):
            self.keeps(self.frames, (scenario, look, name), tuple(map(float, times)))
            self.every.setdefault((scenario, look, name), []).append(float(times[0]))
        spent = SPENT.search(ran.stderr)
        if spent and int(spent.group(1)):
            self.keeps(self.work, (test, look, name), int(spent.group(1)) / 1e9)
        if name == "now":
            self.fell |= set(FELL.findall(ran.stdout))

    def keeps(self, where, key, value):
        where[key] = min(where.get(key, value), value)


def pairs(every, at):
    shares = {}
    for (scenario, look, name), now in every.items():
        was = every.get((scenario, look, "before"), [])
        if name == "now" and look in LOOKS:
            found = shares.setdefault((scenario, look)[at], [])
            found += [late / early - 1 for early, late in zip(was, now) if early]
    return {what: found for what, found in shares.items() if len(found) > 2}


def together(every):
    sways = [max(took) / min(took) - 1 for took in every.values() if len(took) > 1 and min(took)]
    lines = []
    for at, what in ((1, "look"), (0, "scenario")):
        told = [f"{name} {median(found):+.0%}" for name, found in pairs(every, at).items()]
        lines += [f"The median run of now beside the run before it, by {what}: {', '.join(told)}.", ""] if told else []
    if sways:
        lines += [f"The same program again differed by {median(sways):.0%}, at worst by {max(sways):.0%}.", ""]
    return lines


def compared(of, says):
    rows, worse = [], []
    for what, look in sorted({key[:2] for key in of}):
        was, now = (of.get((what, look, name)) for name in ("before", "now"))
        if now is None:
            continue
        first = lambda told: told[0] if isinstance(told, tuple) else told
        share = first(now) / first(was) - 1 if was and first(was) else None
        if share is not None and share > WORSE - 1:
            worse.append(f"{what} in {look} {share:+.0%}")
        change = f"{share:+.0%}" if share is not None else ""
        rows.append(f"| {what} | {look} | {says(was) if was else '-'} | {says(now)} | {change} |")
    return rows, worse


def table(title, of, says, against):
    rows, worse = compared(of, says)
    slower = f"More than {WORSE - 1:.0%} above: {'; '.join(worse) or 'nothing'}."
    return [title, "", f"| What | Look | {against} | now | |", "| - | - | - | - | - |", *rows, "", slower, ""]


def main():
    (KEPT / "frames.log").unlink(missing_ok=True)
    begun, kept = time.monotonic(), Kept()
    names = [name for name in ("before", "now") if (KEPT / f"perf-{name}").exists()]
    if "now" not in names:
        sys.exit("FAILED: nothing is built, run measure.sh build first")
    for round in range(ROUNDS):
        for look in LOOKS:
            for test in IN_EVERY_LOOK:
                for name in names if round % 2 == 0 else names[::-1]:
                    kept.runs(name, test, look)
    for test in ONCE:
        for name in names:
            kept.runs(name, test, LOOKS[0])
    if not kept.frames:
        sys.exit("FAILED: no frame was measured, see frames.log")
    before = KEPT / "before.txt"
    against = before.read_text().strip() if before.exists() else "nothing"
    of_a_frame = lambda told: f"{told[0]:.2f} / {told[1]:.2f}"
    title = f"CPU time of one frame in ms, median / 95th, the quieter of {ROUNDS} rounds."
    told = [f"macOS {platform.mac_ver()[0]}, {time.monotonic() - begun:.0f} s in all.", ""]
    if kept.work:
        said = "Work of a whole measurement in billions of instructions; a busy machine does not change it."
        told += table(said, kept.work, lambda work: f"{work:.2f}", against)
    told += table(title, kept.frames, of_a_frame, against)
    told += together(kept.every)
    told.append(f"Over a limit of its own: {', '.join(sorted(kept.fell)) or 'nothing'}.")
    (KEPT / "frames.md").write_text("\n".join(told) + "\n")
    print("\n".join(told))


main()
