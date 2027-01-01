import os
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SKILL = ".claude/skills/verify-usta/references"
MAP = f"{SKILL}/features"
SOURCES = f"{SKILL}/sources.md"
SHOTS = "scripts/shots"
LIST = "README"
PLAYER = ("scripts/play.sh", "scripts/played/", f"{SHOTS}/ground/", f"{SHOTS}/first/")
NO_PICTURE = "No picture: "
NO_TEST = "none"
WHOLE = "cargo test -p ade-core --test all feature_map::"
WHOLE_LOG, PROGRAMS_LOG = "map.log", "build.log"
PROGRAMS = "build -p ade-ui -p ade-host --features ade-ui/driver"
WITH_THE_DRIVER = "ade-ui"
ENDED = "exit"
RESULT = re.compile(r"^test (\S+) \.\.\. (ok|FAILED|ignored)", re.M)
A_SOURCE = re.compile(r"crates/[a-z-]+/src/.+\.rs")
NOT_A_MODULE = ("mod", "lib", "main")
REFUSED = 2
LAST_LINES = 15
A_LONG_REASON = 400
A_LONG_CELL = 200
LOG_FOLLOWS = " What every order answered: "


class CannotWalk(Exception):
    pass


def told_by(log):
    if not log.is_file():
        raise CannotWalk(f"cargo was not run for {log}: the walk is started by scripts/map-walk.sh")
    said = log.read_text(errors="replace")
    ended = said.rstrip().rsplit("\n", 1)[-1]
    return said, ended == f"{ENDED} 0"


def not_built(what, said, log):
    last = "\n".join(said.strip().splitlines()[-LAST_LINES:])
    return CannotWalk(f"{what} did not build. The last cargo said:\n{last}\nAll of it: {log}")


def is_a_source(path):
    return bool(A_SOURCE.fullmatch(path)) and "/tests/" not in path and not path.endswith("/tests.rs")


class Test:
    def __init__(self, written):
        file, self.name = written.split("::", 1)
        self.file = f"crates/{file}"
        self.crate, inside = file.split("/", 1)
        parts = inside[: -len(".rs")].split("/")
        self.target = "lib" if parts[0] == "src" else parts[1]
        module = parts[1:] if parts[0] == "src" else parts[2:]
        self.module = "::".join(part for part in module if part not in NOT_A_MODULE)

    def is_it(self, ran):
        within = not self.module or ran.startswith(f"{self.module}::")
        return within and (ran == self.name or ran.endswith(f"::{self.name}"))

    def verdict_of(self, ran):
        verdicts = [verdict for name, verdict in ran.get((self.crate, self.target), []) if self.is_it(name)]
        kinds = {"FAILED": "red", "ok": "green", "ignored": "asleep"}
        return next((kinds[verdict] for verdict in kinds if verdict in verdicts), "not run")


class Feature:
    def __init__(self, name):
        told = (ROOT / MAP / f"{name}.md").read_text()
        quoted = told.split("`")[1::2]
        scenario = f"{SHOTS}/map/{name}.txt"
        self.name, self.file = name, f"{MAP}/{name}.md"
        self.scenario = scenario if (ROOT / scenario).is_file() else None
        why_not = [line[len(NO_PICTURE) :] for line in told.splitlines() if line.startswith(NO_PICTURE)]
        self.why_not = " ".join(why_not)
        named = [said for said in quoted if said.endswith(".txt") and " " not in said]
        self.scripts = [said if "/" in said else f"{SHOTS}/{said}" for said in named] + [scenario]
        self.player = PLAYER if self.scenario else ()
        self.code, self.held = [], []
        self.changed, self.map_changed = [], False
        self.played, self.tested, self.disagrees = "", "", []

    def touched_by(self, changed, rewritten):
        tests = {test.file for _, test in self.held if test}

        def is_its(path):
            in_the_code = any(path == code or path.startswith(f"{code}/") for code in self.code)
            plays_it = path.startswith(self.player)
            its_rows = path == SOURCES and self.name in rewritten
            return path == self.file or path in self.scripts or path in tests or in_the_code or plays_it or its_rows

        self.map_changed = self.file in changed
        self.changed = [path for path in changed if is_its(path)]

    def replayed(self, out):
        if not self.scenario:
            self.played = f"no picture: {self.why_not}"
            return
        play = [str(ROOT / "scripts/play.sh"), "feature", self.name, "--as-it-is"]
        told = subprocess.run([*play, "--out", str(out / "pictures")], cwd=ROOT, capture_output=True, text=True)
        said = (told.stderr.strip().splitlines() or [""])[0].replace("play: ", "", 1)
        if told.returncode == REFUSED:
            raise CannotWalk(f"`scripts/play.sh feature {self.name}` was not played: {said}")
        if told.returncode != 0:
            fell, _, log = said.partition(LOG_FOLLOWS)
            short = fell if len(fell) <= A_LONG_CELL else f"{fell[:A_LONG_CELL]}…"
            self.played = f"failed, `{os.path.relpath(log, out)}`" if log else "failed"
            self.disagrees.append(f"the map plays `{self.scenario}`, and {short.replace('|', '/')}")
            return
        picture = Path(told.stdout.strip().splitlines()[-1])
        self.played = f"`{os.path.relpath(picture, out)}`"

    def judged_by(self, ran):
        counted = dict.fromkeys(["green", "red", "asleep", "not run", "without a test"], 0)
        for part, test in self.held:
            kind = test.verdict_of(ran) if test else "without a test"
            counted[kind] += 1
            if kind == "red":
                self.disagrees.append(f"the map says `{test.name}` holds `{part}`, and it fails")
            if kind == "not run":
                self.disagrees.append(f"the map says `{test.name}` holds `{part}`, and no such test ran in `{test.crate}`")
        self.tested = ", ".join(f"{count} {kind}" for kind, count in counted.items() if count) or "none named"


def chapters(sources):
    found, of = {}, None
    for line in sources.splitlines():
        if line.startswith("## "):
            of = found.setdefault(line[3:], [])
        elif of is not None and line.strip():
            of.append(line)
    return found


def rewritten_since(before):
    was, stands = chapters(before), chapters((ROOT / SOURCES).read_text())
    return {name for name in {*was, *stands} if was.get(name) != stands.get(name)}


def features():
    listed = (ROOT / MAP / f"{LIST}.md").read_text().splitlines()
    names = [line[3:].split("]")[0] for line in listed if line.startswith("- [")]
    found = {name: Feature(name) for name in names}
    of = None
    for line in (ROOT / SOURCES).read_text().splitlines():
        cells = [cell.strip().strip("`") for cell in line.split("|")]
        if line.startswith("## "):
            of = found.get(line[3:])
        elif line.startswith("Code: ") and of:
            quoted = line.split("`")[1::2]
            of.code = [f"crates/{path}" if (ROOT / "crates" / path).exists() else path for path in quoted]
        elif line.startswith("| `") and of:
            of.held.append((cells[1], None if cells[3] == NO_TEST else Test(cells[3])))
    return found


class Whole:
    def __init__(self):
        self.told, self.failed = "not compared", []

    def compared(self, out):
        said, _ = told_by(out / WHOLE_LOG)
        results = RESULT.findall(said)
        if not results:
            raise not_built(f"`{WHOLE}`", said, out / WHOLE_LOG)
        self.failed = [(name, why(name, said)) for name, verdict in results if verdict == "FAILED"]
        self.told = f"{len(results) - len(self.failed)} of {len(results)} green"


def why(name, said):
    after = said.split(f"---- {name} stdout ----", 1)[-1].split("\n---- ", 1)[0].split("\nfailures:", 1)[0]
    words = after.split("panicked at", 1)[-1].split("\n", 1)[-1]
    kept = [line.strip() for line in words.splitlines() if line.strip() and not line.startswith("note: ")]
    return " ".join(kept)[:A_LONG_REASON]


def asked_of(walked):
    asked = {}
    for feature in walked:
        for _, test in feature.held:
            if test:
                asked.setdefault((test.crate, test.target), set()).add(test.name)
    return sorted(asked.items())


def log_of(crate, target):
    return f"tests-{crate}-{target}.log"


def wants_programs(walked):
    of_the_window = any(crate == WITH_THE_DRIVER for (crate, _), _ in asked_of(walked))
    return of_the_window or any(feature.scenario for feature in walked)


def cargo_for(walked):
    lines = [(WHOLE_LOG, WHOLE[len("cargo ") :])]
    if wants_programs(walked):
        lines.append((PROGRAMS_LOG, PROGRAMS))
    for (crate, target), names in asked_of(walked):
        which = "--lib" if target == "lib" else f"--test {target}"
        driver = " --features driver" if crate == WITH_THE_DRIVER else ""
        asked = f"test -p {crate}{driver} {which} --no-fail-fast -- {' '.join(sorted(names))}"
        lines.append((log_of(crate, target), asked))
    return lines


def built(walked, out):
    said, well = told_by(out / PROGRAMS_LOG) if wants_programs(walked) else ("", True)
    if not well:
        raise not_built("Usta with the driver", said, out / PROGRAMS_LOG)


def tested(walked, out):
    ran = {}
    for (crate, target), _ in asked_of(walked):
        said, well = told_by(out / log_of(crate, target))
        ran[(crate, target)] = RESULT.findall(said)
        if not well and not ran[(crate, target)]:
            raise not_built(f"the tests of {crate}", said, out / log_of(crate, target))
    for feature in walked:
        feature.judged_by(ran)
