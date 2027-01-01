import contextlib
import json
import os
import platform
import re
import shutil
import signal
import sqlite3
import subprocess
import sys
import tempfile
import time
import uuid
from pathlib import Path
from statistics import median

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

from person import pixels, pretended

KEPT = Path(sys.argv[1])
RELEASES = "https://github.com/XXX1694/usta/releases"
BEFORE = os.environ.get("USTA_BEFORE", "v0.6.0-beta.30")
STARTS = 5
SETTLES, LASTS, TURNS = 5, 10, 2
TASK = "Watch the tide"
WEIGHTS = ("*.tzf*", "*.onnx*", "tinylid*")
SERVER = "WindowServer"
GLASS = (
    "| State | Glass | WindowServer, % of a core | Usta, % of a core | WindowServer, Energy Impact "
    "| Usta, Energy Impact | The desk behind: frames a second, gaps median, 95th, worst in ms |"
)


def told(*words, **how):
    return subprocess.run([str(word) for word in words], check=True, capture_output=True, text=True, **how).stdout


def image(name, address):
    folder = KEPT / "images" / name
    app, packed = folder / "Usta.app", folder / "Usta.dmg"
    if not app.exists():
        folder.mkdir(parents=True, exist_ok=True)
        told("curl", "-fsSL", "--retry", "3", "-o", packed, address)
        with tempfile.TemporaryDirectory(prefix="usta-dmg-") as mounted:
            told("hdiutil", "attach", "-nobrowse", "-readonly", "-mountpoint", mounted, packed)
            shutil.copytree(Path(mounted) / "Usta.app", app, symlinks=True)
            told("hdiutil", "detach", mounted)
    return app


def version_of(app):
    return told("plutil", "-extract", "CFBundleShortVersionString", "raw", app / "Contents/Info.plist").strip()


def program(app):
    return app / "Contents" / "MacOS" / "Usta"


def helper(name):
    built = KEPT / name
    if not built.exists():
        told("swiftc", "-O", "-o", built, HERE / f"{name}.swift")
    return built


def purges():
    return subprocess.run(["sudo", "-n", "purge"], capture_output=True).returncode == 0


def starts(app, is_cold):
    if is_cold:
        purges()
    begun = time.monotonic()
    ran = subprocess.Popen([program(app), "--smoke"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    took = None
    for line in ran.stdout:
        if line.startswith("SMOKE_OK"):
            took = (time.monotonic() - begun) * 1000
    ran.wait()
    return took


def cold_start(apps):
    can_purge = purges()
    rows = {}
    for app in apps:
        starts(app, False)
    for at in range(STARTS):
        for app in apps if at % 2 == 0 else apps[::-1]:
            for is_cold in ([True, False] if can_purge else [False]):
                rows.setdefault((app, is_cold), []).append(starts(app, is_cold))
    lines = ["| From the start to the first frame | " + " | ".join(f"{version_of(app)}" for app in apps) + " |"]
    lines.append("| - |" + " - |" * len(apps))
    for is_cold in (True, False):
        took = [[ms for ms in rows.get((app, is_cold), []) if ms] for app in apps]
        if all(took):
            cells = [f"{median(ms):.0f} ms ({min(ms):.0f} to {max(ms):.0f})" for ms in took]
            name = "after `purge`, the disk is read" if is_cold else "again, the disk is remembered"
            lines.append(f"| {name}, {STARTS} times | " + " | ".join(cells) + " |")
    return lines


def seconds(clock):
    whole = 0.0
    for part in clock.replace("-", ":").split(":"):
        whole = whole * 60 + float(part)
    return whole


def spent(pids):
    if not pids:
        return 0.0
    heard = subprocess.run(["ps", "-o", "time=", "-p", ",".join(map(str, pids))], capture_output=True, text=True)
    return sum(seconds(line.strip()) for line in heard.stdout.splitlines() if line.strip())


def found(*words):
    heard = subprocess.run(["pgrep", *map(str, words)], capture_output=True, text=True)
    return [int(pid) for pid in heard.stdout.split()]


class Stage:
    def __init__(self, app):
        self.app = app
        self.room = Path(tempfile.mkdtemp(prefix="usta-measure-", dir="/tmp")).resolve()
        self.home, self.data = self.room / "home", self.room / "data" / "usta.db"
        self.world = pretended.World(self.home, self.home / "Work" / "harbour")
        self.world.stands()
        self.world.claude_is("in")
        self.data.parent.mkdir()
        self.process, self.is_solid = None, False
        known = {str(self.world.project): {"hasTrustDialogAccepted": True}}
        greeted = {"hasCompletedOnboarding": True, "projects": known}
        (self.home / ".claude.json").write_text(json.dumps(greeted))

    def opens(self, glass):
        chosen = {"updates_itself": False, "glass": glass}
        (self.data.parent / "settings.json").write_text(json.dumps(chosen))
        environment = {
            "HOME": str(self.home),
            "USER": "ada",
            "LOGNAME": "ada",
            "SHELL": "/bin/zsh",
            "LANG": "en_US.UTF-8",
            "TMPDIR": os.environ.get("TMPDIR", "/tmp"),
            "PATH": f"{self.world.programs}:/usr/bin:/bin:/usr/sbin:/sbin",
            "USTA_NOT_COUNTED": "1",
        }
        words = [program(self.app), "--data", self.data, self.world.project]
        log = open(KEPT / "window.log", "a")
        self.process = subprocess.Popen(words, cwd=self.home, env=environment, stdout=log, stderr=log)
        said = told(helper("seen"), self.process.pid)
        self.is_solid |= "LESS transparency true" in said
        print(glass, " ".join(said.split()), flush=True)

    def closes(self):
        if self.process and self.process.poll() is None:
            self.process.send_signal(signal.SIGTERM)
            with contextlib.suppress(subprocess.TimeoutExpired):
                self.process.wait(10)
            if self.process.poll() is None:
                self.process.kill()
                self.process.wait()

    def lets_the_host_end(self):
        for pid in found("-f", self.room):
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, signal.SIGTERM)
        end = time.monotonic() + 15
        while found("-f", self.room) and time.monotonic() < end:
            time.sleep(0.2)

    def puts_a_task_ahead(self):
        self.lets_the_host_end()
        now = int(time.time() * 1000)
        with contextlib.closing(sqlite3.connect(self.data)) as store, store:
            (project,) = store.execute("SELECT id FROM projects").fetchone()
            row = {
                "id": str(uuid.uuid4()),
                "position": 0,
                "project_id": project,
                "text": TASK,
                "place": "new_copy",
                "check_kind": "none",
                "after_kind": "now",
                "model": "opus",
                "effort": "high",
                "mode": "auto",
                "state": "waiting",
                "created_at": now,
                "changed_at": now,
            }
            names, marks = ", ".join(row), ", ".join("?" * len(row))
            store.execute(f"INSERT INTO queue_tasks ({names}) VALUES ({marks})", list(row.values()))

    def has_an_agent_at_work(self):
        with contextlib.closing(sqlite3.connect(self.data)) as store:
            state, reason = store.execute("SELECT state, reason FROM queue_tasks").fetchone()
        self.stands = f"the task is {state}, {reason}"
        return state == "working"

    def journal(self):
        logs = self.data.parent.glob("usta-logs/*.log")
        return "\n".join(log.read_text() for log in logs)

    def ends(self):
        self.closes()
        for pid in found("-f", self.room):
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, signal.SIGKILL)
        (KEPT / "window-journal.log").write_text(self.journal())
        shutil.rmtree(self.room, ignore_errors=True)


def watched(stage):
    own = [stage.process.pid] if stage and stage.process else []
    servers = found("-x", SERVER)
    moving = subprocess.Popen([helper("behind"), str(LASTS + 8)], stdout=subprocess.PIPE, text=True)
    time.sleep(2)
    print(looks(), flush=True)
    words = ["sudo", "-n", "powermetrics", "--samplers", "tasks", "--show-process-energy", "-n", "1", "-i"]
    power = subprocess.Popen([*words, str(LASTS * 1000)], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    begun, before = time.monotonic(), (spent(servers), spent(own))
    time.sleep(LASTS)
    after, lasted = (spent(servers), spent(own)), time.monotonic() - begun
    seen = re.search(r"^BEHIND (.*)$", moving.communicate()[0], re.M)
    told_of_power = power.communicate()[0]
    with open(KEPT / "power.log", "a") as log:
        log.write(told_of_power)
    server, usta = ((late - early) / lasted * 100 for early, late in zip(before, after))
    behind = seen.group(1) if seen else "not seen"
    return server, usta, impact_of(SERVER, told_of_power), impact_of("Usta", told_of_power), behind


def impact_of(name, told_of_power):
    line = re.search(rf"^{name} .*?([\d.]+)\s*$", told_of_power, re.M)
    return float(line.group(1)) if line else 0.0


def looks():
    colours = []
    for at in range(2):
        picture = KEPT / f"looks-{at}.png"
        told("screencapture", "-x", "-t", "png", picture)
        told("sips", "-s", "format", "bmp", picture, "--out", picture.with_suffix(".bmp"))
        colours.append(pixels.spots(picture.with_suffix(".bmp"), 24))
        time.sleep(0.3)
    moved = sum(max(abs(a - b) for a, b in zip(*pair)) > 3 for pair in zip(*colours))
    said = [f"#{red:02x}{green:02x}{blue:02x}" for blue, green, red in colours[0]]
    return f"{moved} of {len(said)} spots of the screen move, down its middle {' '.join(said[12::24][::3])}"


def glass(app):
    rows = {("no window of Usta", ""): [watched(None)]}
    stage = Stage(app)
    try:
        stage.opens("tinted")
        time.sleep(SETTLES)
        stage.closes()
        for state in ("at rest", "an agent at work"):
            if state != "at rest":
                stage.puts_a_task_ahead()
                stage.opens("tinted")
                end = time.monotonic() + 60
                while not stage.has_an_agent_at_work() and time.monotonic() < end:
                    time.sleep(0.5)
                if not stage.has_an_agent_at_work():
                    state = stage.stands
                    print(stage.journal()[-3000:], flush=True)
                stage.closes()
            for _ in range(TURNS):
                for chosen in ("tinted", "off"):
                    stage.opens(chosen)
                    time.sleep(SETTLES)
                    rows.setdefault((state, chosen), []).append(watched(stage))
                    stage.closes()
    finally:
        stage.ends()
    lines = [GLASS, "| - |" + " - |" * 6]
    for (state, chosen), heard in rows.items():
        cells = [f"{median(one[at] for one in heard):.1f}" for at in range(4)]
        behind = "; ".join(one[4] for one in heard)
        lines.append(f"| {state} | {chosen} | {' | '.join(cells)} | {behind} |")
    if stage.is_solid:
        lines += ["", "macOS reduces transparency here, so nothing was glass: these numbers say nothing."]
    return lines


def weight(app):
    packed = app.with_name("Usta.dmg").stat().st_size
    heavy = [str(file.relative_to(app)) for name in WEIGHTS for file in app.rglob(name)]
    files = {file.name: file.stat().st_size for file in (app / "Contents/MacOS").iterdir()}
    said = ", ".join(f"{name} {size / 1e6:.1f} MB" for name, size in files.items())
    return [f"Usta.dmg of {version_of(app)}: {packed} bytes; {said}; weights of a voice in it: {', '.join(heavy) or 'none'}."]


def main():
    now = image("now", f"{RELEASES}/latest/download/Usta.dmg")
    before = image("before", f"{RELEASES}/download/{BEFORE}/Usta.dmg")
    head = [f"macOS {platform.mac_ver()[0]}, {told('sysctl', '-n', 'machdep.cpu.brand_string').strip()}, {os.cpu_count()} cores"]
    print("free on the disk:", shutil.disk_usage("/tmp").free // 10**9, "GB", flush=True)
    parts = {"weight": lambda: weight(now), "start": lambda: cold_start([before, now]), "glass": lambda: glass(now)}
    lines = head
    for name, goes in parts.items():
        if not sys.argv[2:] or name in sys.argv[2:]:
            lines += ["", *goes()]
            (KEPT / "window.md").write_text("\n".join(lines) + "\n")
    print("\n".join(lines))


main()
