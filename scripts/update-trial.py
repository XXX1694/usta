import contextlib
import hashlib
import http.server
import json
import os
import re
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
USAGE = "usage: update-trial.py <ade-ui with the driver> <folder for pictures> [en | ru]"
IMAGE = "Usta.dmg"
BESIDE = ".Usta.app.update"
HOST = "usta-host"
LAYOUT = "layout.json"
SETTINGS = "settings.json"
CELL = "bar-version"
GALLERY = ["Feathers of versions", "The fall of a feather", "The wing", "Films"]
ABOUT = {"en": "About Usta", "ru": "О программе"}
OLD, NEW, LAME = 30, 31, 32
WORDS = {
    "en": {
        "out": ("New version", "Update"),
        "coming": (r"Downloading \d+%", "Cancel"),
        "ready": ("is ready", "Restart"),
        "damaged": ("File is damaged", "Retry"),
        "stopped": ("Stopped at 41%", "Retry"),
        "closed": ("Can’t write here", "Show"),
        "foreign": ("Wrong signature", "Details"),
        "lame": ("Did not start", "Retry"),
    },
    "ru": {
        "out": ("Новая версия", "Обновить"),
        "coming": (r"Загрузка \d+\s?%", "Отмена"),
        "ready": ("готова", "Перезапустить"),
        "damaged": ("Файл повреждён", "Ещё раз"),
        "stopped": (r"Обрыв на 41\s?%", "Ещё раз"),
        "closed": ("Нет доступа", "Показать"),
        "foreign": ("Чужая подпись", "Подробнее"),
        "lame": ("Не запустилась", "Ещё раз"),
    },
}


def run(*words):
    done = subprocess.run([str(word) for word in words], capture_output=True, text=True)
    if done.returncode != 0:
        sys.exit(f"{words[0]} failed: {done.stderr.strip()}")
    return done.stdout


class Page:
    def __init__(self):
        self.image, self.tag, self.mode, self.asked = b"", "", "", []
        page = self

        class Answers(http.server.BaseHTTPRequestHandler):
            def log_message(self, *_):
                pass

            def do_GET(self):
                with contextlib.suppress(BrokenPipeError, ConnectionResetError):
                    page.answers(self)

        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Answers)
        self.home = f"http://127.0.0.1:{self.server.server_address[1]}/"
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def offers(self, image, build, mode=""):
        self.image, self.tag, self.mode = image.read_bytes(), f"v{VERSION}-beta.{build}", mode

    def answers(self, guest):
        wanted = guest.headers.get("Range")
        self.asked.append(f"{guest.path} {wanted or ''}".strip())
        if guest.path == "/latest":
            return self.sends(guest, json.dumps(self.latest()).encode(), 0)
        if guest.path != f"/{self.tag}/{IMAGE}":
            return guest.send_error(404)
        first = int(re.sub(r"\D", "", wanted)) if wanted else 0
        self.sends(guest, self.image, first)

    def latest(self):
        digest = "sha256:" + hashlib.sha256(self.image).hexdigest()
        asset = {"name": IMAGE, "size": len(self.image), "digest": digest}
        news = [
            "One slow session no longer holds the others",
            "A question of an agent is asked everywhere at once",
            "The window asks before it stops an agent",
        ]
        body = "## What's Changed\n" + "".join(f"* {line} by @dev in https://example.com/1\n" for line in news)
        return {"tag_name": self.tag, "assets": [asset], "body": body}

    def sends(self, guest, body, first):
        mode = self.mode if body is self.image else ""
        whole = len(body)
        ends = whole * 41 // 100 + 4096 if mode == "stops" else whole
        if mode == "damaged":
            body = body[: whole // 2] + bytes([body[whole // 2] ^ 1]) + body[whole // 2 + 1 :]
        guest.send_response(206 if first else 200)
        if first:
            guest.send_header("Content-Range", f"bytes {first}-{whole - 1}/{whole}")
        guest.send_header("Content-Length", str(whole - first))
        guest.end_headers()
        step = max(1, whole // 100)
        for at in range(first, ends, step):
            guest.wfile.write(body[at : min(at + step, ends)])
            if mode == "slow":
                time.sleep(0.1)


class Window:
    def __init__(self, door):
        self.door = door

    def says(self, line):
        with socket.socket(socket.AF_UNIX) as wire:
            wire.settimeout(60)
            wire.connect(str(self.door))
            wire.sendall((line + "\n").encode())
            with wire.makefile() as heard:
                return json.loads(heard.readline())

    def is_open(self):
        try:
            return self.says("windows").get("ok", False)
        except (OSError, ValueError):
            return False

    def label(self, name):
        found = self.says(f"find id:{name}").get("elements") or [{}]
        return found[0].get("label") or ""

    def does(self, line):
        told = self.says(line)
        if not told.get("ok"):
            sys.exit(f"{line}: {told.get('error')}")


class Trial:
    def __init__(self, program, pictures, tongue):
        self.program, self.pictures, self.tongue = program, pictures, tongue
        self.room = Path(tempfile.mkdtemp(prefix="usta-", dir="/tmp")).resolve()
        self.apps = self.room / "Apps"
        self.place = self.apps / "Usta.app"
        self.data = self.room / "data" / "usta.db"
        self.page = Page()
        self.window = Window(self.room / "door")
        self.began, self.seen = time.monotonic(), 0

    def told(self, what):
        self.seen += 1
        print(f"ok {self.seen:2} {time.monotonic() - self.began:6.1f} s  {what}", flush=True)

    def fails(self, what):
        with contextlib.suppress(SystemExit, OSError, ValueError):
            self.shoot("failed")
        print("asked: " + ", ".join(self.page.asked[-8:]))
        for log in sorted((self.room / "data").glob("usta-logs/*.log")):
            print(log.read_text(errors="replace")[-3000:])
        sys.exit(f"FAILED {what}")

    def app(self, bundle, build, identity, script=None):
        program = bundle / "Contents" / "MacOS" / "Usta"
        program.parent.mkdir(parents=True)
        if script:
            program.write_text(script)
            program.chmod(0o755)
            resources = bundle / "Contents" / "Resources"
            resources.mkdir()
            (resources / "weight").write_bytes(os.urandom(2_000_000))
        else:
            shutil.copy(self.program, program)
            shutil.copy(self.program.with_name(HOST), program.with_name(HOST))
        info = run(ROOT / "scripts/release/info-plist.sh", VERSION, build)
        (bundle / "Contents" / "Info.plist").write_text(info)
        run("codesign", "--force", "--timestamp=none", "--sign", identity, bundle)

    def image(self, name, build, identity, script=None):
        source = self.room / name
        self.app(source / "Usta.app", build, identity, script)
        image = self.room / f"{name}.dmg"
        run("hdiutil", "create", "-quiet", "-fs", "HFS+", "-format", "UDZO", "-srcfolder", source, image)
        if TEAM:
            run("codesign", "--force", "--timestamp=none", "--sign", IDENTITY, image)
        shutil.rmtree(source)
        return image

    def opens(self):
        environment = {
            **os.environ,
            "GPUI_KIT_DRIVER": f"socket:{self.window.door}",
            "GPUI_KIT_DRIVER_SIZE": "1440x900",
            "USTA_DRIVER_UPDATES": self.page.home,
            "USTA_DRIVER_TEAM": TEAM,
            "USTA_TONGUE": self.tongue,
        }
        projects = [self.room / name for name in ("harbor", "kiln")]
        for project in projects:
            run("git", "init", "-q", project)
        words = [self.place / "Contents/MacOS/Usta", "--data", self.data, *projects]
        log = open(self.room / "told", "w")
        self.process = subprocess.Popen(words, env=environment, stdout=log, stderr=log, start_new_session=True)
        threading.Thread(target=self.process.wait, daemon=True).start()

    def runs(self, program):
        found = subprocess.run(["pgrep", "-f", str(program)], capture_output=True, text=True)
        return [int(number) for number in found.stdout.split()]

    def is_up(self):
        host = self.place / "Contents" / "MacOS" / HOST
        return self.window.is_open() and bool(self.runs(host))

    def until(self, what, is_so, seconds=60, said=None):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            with contextlib.suppress(OSError, ValueError):
                if is_so():
                    return self.told(what)
            time.sleep(0.2)
        self.fails(f"{what}, but it says {said}" if said else what)

    def shows(self, state, seconds=120):
        line, _ = WORDS[self.tongue][state]
        between = r"\) " if state == "ready" else r"\), "
        named = re.escape(f"Usta {VERSION} (") + r"\d+" + between + line
        said = {}

        def is_so():
            said["cell"] = self.window.label(CELL)
            return re.fullmatch(named, said["cell"])

        self.until(f"the cell says {line}", is_so, seconds, said)

    def shoot(self, name):
        for width, height in [(1440, 900), (1000, 700), (880, 640)]:
            self.window.does(f"resize {width} {height}")
            self.window.does("wait 300")
            self.window.does(f"screenshot {self.pictures / f'{self.tongue}-{name}-{width}.png'}")
        self.window.does("resize 1440 900")

    def burst(self, name, count):
        for turn in range(count):
            try:
                self.window.says(f"screenshot {self.pictures / f'{self.tongue}-{name}-{turn:02}.png'}")
            except (OSError, ValueError):
                return False
        return True

    def remembers(self, seen, itself):
        self.data.parent.mkdir(parents=True)
        kept = {"release_asked_at": 1, "release_seen": seen}
        (self.data.parent / LAYOUT).write_text(json.dumps(kept))
        (self.data.parent / SETTINGS).write_text(json.dumps({"updates_itself": itself}))

    def looks_around(self):
        self.window.does("key cmd-k")
        self.window.does("wait 400")
        self.window.does(f"type {ABOUT[self.tongue]}")
        self.window.does("wait 400")
        self.window.does("key enter")
        self.until("the wing is there", lambda: self.window.label("about-wing"))
        self.shoot("wing")
        self.window.does("key left")
        self.shoot("wing-left")
        self.window.does("click id:about-done")

    def is_plain(self, build):
        return self.build() == build and self.window.label(CELL) == f"Usta {VERSION}"

    def acts(self):
        self.window.does(f"click id:{CELL}")

    def answers(self, name):
        self.acts()
        self.until("the window of the version is open", lambda: self.window.label("question-answer"))
        self.window.does("wait 400")
        self.shoot(name)
        again = WORDS[self.tongue]["damaged"][1]
        is_beside = self.window.label("question-other") == again
        self.window.does(f"click id:question-{'other' if is_beside else 'answer'}")

    def build(self):
        return int(run("/usr/libexec/PlistBuddy", "-c", "Print CFBundleVersion", self.place / "Contents/Info.plist"))

    def stands(self, build, what):
        beside = sorted(path.name for path in self.apps.iterdir())
        if self.build() != build or beside != ["Usta.app"]:
            self.fails(f"{what}: {self.build()} in {beside}")
        run("codesign", "--verify", "--strict", "--deep", self.place)
        self.told(f"{what}: build {build} is whole and alone in its folder")

    def restarts(self, build, what, seconds):
        closed = threading.Event()

        def is_back():
            if not self.window.is_open():
                closed.set()
                return False
            return closed.is_set() and self.build() == build and self.is_up()

        self.acts()
        if not self.burst(f"folds-{build}", 30):
            closed.set()
        self.until(what, is_back, seconds)
        self.burst(f"unfolds-{build}", 8)

    def goes(self):
        own = IDENTITY
        good = self.image("good", NEW, own)
        strange = self.image("strange", NEW, "-", "#!/bin/sh\nexit 1\n") if TEAM else None
        lame = self.image("lame", LAME, own, "#!/bin/sh\n[ \"$1\" = --begins ]\n")
        self.app(self.place, OLD, own)
        self.page.offers(good, NEW, "slow")
        self.remembers("0.5.2-beta.29", itself=False)
        self.opens()
        self.until("the old Usta is open beside its host", self.is_up)
        self.burst("fall", 16)
        self.until("what is new is told", lambda: self.window.label("news-done"))
        self.shoot("news")
        self.window.does("click id:news-done")
        self.shows("out")
        self.shoot("out")

        self.acts()
        self.shows("coming")
        self.shoot("coming")
        self.answers("coming-window")
        self.shows("out")
        time.sleep(1)

        self.page.offers(good, NEW, "damaged")
        self.acts()
        self.shows("damaged")
        self.shoot("damaged")
        self.stands(OLD, "after a damaged file")

        self.page.offers(good, NEW, "stops")
        self.answers("damaged-window")
        self.shows("stopped")
        self.shoot("stopped")
        self.stands(OLD, "after a broken connection")

        self.page.offers(good, NEW)
        self.apps.chmod(0o555)
        self.answers("stopped-window")
        self.shows("closed")
        self.shoot("closed")
        self.apps.chmod(0o755)
        self.stands(OLD, "without rights")

        if strange:
            self.page.offers(strange, NEW)
            self.answers("closed-window")
            self.shows("foreign")
            self.shoot("foreign")
            self.stands(OLD, "after a wrong signature")

        if self.tongue == "en":
            self.page.offers(good, NEW)
            self.answers("ready-window")
            self.shows("ready")
            self.apps.chmod(0o555)
            self.restarts(OLD, "without rights at the last moment the old one opens again", 60)
            self.shows("closed")
            self.shoot("closed-at-last")
            self.apps.chmod(0o755)

            self.page.offers(lame, LAME)
            self.answers("lame-window")
            self.shows("ready")
            self.restarts(OLD, "a new Usta that does not start gives the place back", 180)
            self.shows("lame")
            self.shoot("lame")
            self.until("the lame one is gone", lambda: not (self.apps / BESIDE).exists())
            self.stands(OLD, "after a start that failed")

        self.page.offers(good, NEW)
        self.answers("last-window")
        self.shows("ready")
        self.shoot("ready")
        if self.build() != OLD:
            self.fails("nothing changes before the restart")
        self.restarts(NEW, "the new Usta is open in the place of the old one", 120)
        self.until("the old one is gone", lambda: not (self.apps / BESIDE).exists())
        self.stands(NEW, "after the restart")
        self.until("the feather is gone", lambda: self.is_plain(NEW))
        self.until("the image is gone", lambda: not list((self.room / "data/update").glob("*.dmg")))
        self.shoot("new")
        self.looks_around()
        ranges = [line for line in self.page.asked if "bytes=" in line]
        if not ranges:
            self.fails("a broken download goes on where it was")
        self.told(f"a broken download went on: {ranges[0]}")
        if self.tongue == "en":
            self.shows_the_gallery()

    def closes(self, what):
        with contextlib.suppress(OSError, ValueError):
            self.window.says("key cmd-q")
        self.until(what, lambda: self.process.poll() is not None and not self.window.is_open())

    def shows_the_switch(self):
        self.window.does("click id:bar-settings")
        for width, height in [(1440, 900), (880, 640)]:
            self.window.does(f"resize {width} {height}")
            self.window.does("wait 300")
            found = self.window.says("find id:settings-updates-itself").get("elements") or []
            if not found:
                self.fails("the switch stands in Settings")
            below = found[0]["bounds"]["y"] - height / 2
            self.window.does(f"scroll {width * 0.6:.0f} {height / 2:.0f} 0 {-below:.0f}")
            self.window.does("wait 300")
            self.window.does(f"screenshot {self.pictures / f'{self.tongue}-switch-{width}.png'}")
        self.window.does("resize 1440 900")
        self.told("the switch stands in Settings")

    def goes_by_itself(self):
        good = self.image("good", NEW, IDENTITY)
        self.app(self.place, OLD, IDENTITY)
        self.page.offers(good, NEW)
        self.remembers(f"{VERSION}-beta.{OLD}", itself=True)
        self.opens()
        self.until("the old Usta is open beside its host", self.is_up)
        self.shows("ready")
        self.shoot("ready-by-itself")
        self.shows_the_switch()
        loads = [line for line in self.page.asked if IMAGE in line]
        if len(loads) != 1 or self.build() != OLD:
            self.fails(f"it came once and nothing is changed yet: {loads}, {self.build()}")
        self.closes("a quit asks nothing")
        self.until("the new one went in after the quit", lambda: self.build() == NEW)
        time.sleep(3)
        if self.window.is_open():
            self.fails("nothing opens by itself")
        self.told("nothing opened by itself")

        self.opens()
        self.until("the new one is open beside its host", self.is_up)
        self.process.kill()
        self.until("a new one that falls gives the place back", lambda: self.build() == OLD)
        self.until("the old one opens beside its host and says so", self.is_up)
        self.shows("lame")
        self.shoot("fell-by-itself")
        self.closes("the old one is closed")
        time.sleep(3)
        if self.build() != OLD:
            self.fails("what fell is not put in place again")
        self.told("what fell is not put in place again")

        kept = {"release_asked_at": 1, "release_seen": f"{VERSION}-beta.{NEW}"}
        (self.data.parent / LAYOUT).write_text(json.dumps(kept))
        self.opens()
        self.until("the old Usta is open again beside its host", self.is_up)
        self.shows("ready")
        loads = [line for line in self.page.asked if IMAGE in line]
        if len(loads) != 1:
            self.fails(f"what is on the disk is not loaded again: {loads}")
        self.closes("it is closed again")
        self.opens()
        self.until("who opens it at once gets the new one", lambda: self.is_plain(NEW))
        self.until("the old one is gone", lambda: not (self.apps / BESIDE).exists())
        self.stands(NEW, "after a quit")
        self.until("the image is gone", lambda: not list((self.room / "data/update").glob("*.dmg")))

    def shows_the_gallery(self):
        self.window.says("quit")
        self.until("the window is closed", lambda: not self.window.is_open())
        environment = {
            **os.environ,
            "GPUI_KIT_DRIVER": f"socket:{self.window.door}",
            "GPUI_KIT_DRIVER_SIZE": "1000x900",
            "USTA_TONGUE": self.tongue,
        }
        shown = subprocess.Popen([self.program, "--gallery"], env=environment, start_new_session=True)
        threading.Thread(target=shown.wait, daemon=True).start()
        self.until("the gallery is open", self.window.is_open)
        for title in GALLERY:
            named = title.lower().replace(" ", "-")
            self.window.does(f"click id:gallery-contents-{named}")
            self.window.does("wait 400")
            self.window.does(f"screenshot {self.pictures / f'gallery-{named}.png'}")
            self.window.does("scroll 500 450 0 200000")
        self.told("the gallery shows the feathers")

    def ends(self):
        with contextlib.suppress(OSError, ValueError):
            self.window.says("quit")
        time.sleep(2)
        for own in self.runs(self.room):
            with contextlib.suppress(ProcessLookupError):
                os.kill(own, signal.SIGKILL)
        self.apps.chmod(0o755)
        shutil.rmtree(self.room, ignore_errors=True)


manifest = (ROOT / "Cargo.toml").read_text()
VERSION = re.search(r'^version = "(.*)"', manifest, re.M).group(1)
IDENTITY = os.environ.get("USTA_TRIAL_SIGN", "-")
TEAM = os.environ.get("USTA_TRIAL_TEAM", "")
if len(sys.argv) not in (3, 4) or sys.argv[-1] not in WORDS and len(sys.argv) == 4:
    sys.exit(USAGE)
if not Path(sys.argv[1]).resolve().with_name(HOST).is_file():
    sys.exit(f"FAILED: {HOST} does not lie beside {Path(sys.argv[1]).name}: cargo build -p ade-ui -p ade-host --features ade-ui/driver")
shown = Path(sys.argv[2]).resolve()
shown.mkdir(parents=True, exist_ok=True)
seen = 0
for walks in (Trial.goes_by_itself, Trial.goes):
    trial = Trial(Path(sys.argv[1]).resolve(), shown, sys.argv[3] if len(sys.argv) == 4 else "en")
    try:
        walks(trial)
    finally:
        trial.ends()
    seen += trial.seen
print(f"UPDATE_OK {seen} checks, {'signed for ' + TEAM if TEAM else 'signed by nobody'}")
