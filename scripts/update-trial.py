import contextlib
import hashlib
import http.server
import json
import os
import re
import shutil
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
LAYOUT = "layout.json"
GALLERY = ["Feathers of versions", "The fall of a feather", "The wing", "Films"]
ABOUT = {"en": "About Usta", "ru": "О программе"}
OLD, NEW, LAME = 30, 31, 32
WORDS = {
    "en": {
        "out": ("New version", "Update"),
        "coming": (r"Downloading \d+%", "Cancel"),
        "ready": ("Ready", "Restart"),
        "damaged": ("File is damaged", "Retry"),
        "stopped": ("Stopped at 41%", "Retry"),
        "closed": ("Can’t write here", "Show"),
        "foreign": ("Wrong signature", "Details"),
        "lame": ("Did not start", "Retry"),
    },
    "ru": {
        "out": ("Новая версия", "Обновить"),
        "coming": (r"Загрузка \d+\s%", "Отмена"),
        "ready": ("Готово", "Перезапустить"),
        "damaged": ("Файл повреждён", "Снова"),
        "stopped": (r"Обрыв на 41\s%", "Снова"),
        "closed": ("Нет прав", "Показать"),
        "foreign": ("Чужая подпись", "Подробнее"),
        "lame": ("Не запустилась", "Снова"),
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
        old = subprocess.Popen(words, env=environment, stdout=log, stderr=log, start_new_session=True)
        threading.Thread(target=old.wait, daemon=True).start()

    def until(self, what, is_so, seconds=60, said=None):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            with contextlib.suppress(OSError, ValueError):
                if is_so():
                    return self.told(what)
            time.sleep(0.2)
        self.fails(f"{what}, but it says {said}" if said else what)

    def shows(self, state, seconds=120):
        line, act = WORDS[self.tongue][state]
        named = re.escape(f"Usta {VERSION} (") + r"\d+\), " + line
        said = {}

        def is_so():
            said["row"] = self.window.label("sidebar-release")
            said["act"] = self.window.label("sidebar-release-act")
            return re.fullmatch(named, said["row"]) and said["act"] == act

        self.until(f"the row says {line}, {act}", is_so, seconds, said)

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

    def remembers(self, seen):
        self.data.parent.mkdir(parents=True)
        kept = {"release_asked_at": 1, "release_seen": seen}
        (self.data.parent / LAYOUT).write_text(json.dumps(kept))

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

    def acts(self):
        self.window.does("click id:sidebar-release-act")

    def answers(self, name):
        self.window.does("click id:sidebar-release")
        self.until("the window of the version is open", lambda: self.window.label("question-answer"))
        self.window.does("wait 400")
        self.shoot(name)
        self.window.does("click id:question-answer")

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
            return closed.is_set() and self.build() == build

        self.acts()
        if not self.burst(f"folds-{build}", 30):
            closed.set()
        self.until(what, is_back, seconds)
        self.burst(f"unfolds-{build}", 8)

    def goes(self):
        own = IDENTITY
        good = self.image("good", NEW, own)
        strange = self.image("strange", NEW, "-", "#!/bin/sh\nexit 1\n") if TEAM else None
        lame = self.image("lame", LAME, own, "#!/bin/sh\nexit 1\n")
        self.app(self.place, OLD, own)
        self.page.offers(good, NEW, "slow")
        self.remembers("0.5.2-beta.29")
        self.opens()
        self.until("the old Usta is open", self.window.is_open)
        self.burst("fall", 16)
        self.until("what is new is told", lambda: self.window.label("news-done"))
        self.shoot("news")
        self.window.does("click id:news-done")
        self.shows("out")
        self.shoot("out")

        self.acts()
        self.shows("coming")
        self.shoot("coming")
        self.acts()
        self.shows("out")
        time.sleep(1)

        self.page.offers(good, NEW, "damaged")
        self.acts()
        self.shows("damaged")
        self.shoot("damaged")
        self.stands(OLD, "after a damaged file")

        self.page.offers(good, NEW, "stops")
        self.acts()
        self.shows("stopped")
        self.shoot("stopped")
        self.stands(OLD, "after a broken connection")

        self.page.offers(good, NEW)
        self.apps.chmod(0o555)
        self.acts()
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
            self.until("the copy is gone", lambda: not (self.apps / BESIDE).exists())

            self.page.offers(lame, LAME)
            self.answers("foreign-window")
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
        self.until("the row is gone", lambda: not self.window.label("sidebar-release"))
        self.until("the image is gone", lambda: not list((self.room / "data/update").glob("*.dmg")))
        self.shoot("new")
        self.looks_around()
        ranges = [line for line in self.page.asked if "bytes=" in line]
        if not ranges:
            self.fails("a broken download goes on where it was")
        self.told(f"a broken download went on: {ranges[0]}")
        if self.tongue == "en":
            self.shows_the_gallery()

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
        self.apps.chmod(0o755)
        shutil.rmtree(self.room, ignore_errors=True)


manifest = (ROOT / "Cargo.toml").read_text()
VERSION = re.search(r'^version = "(.*)"', manifest, re.M).group(1)
IDENTITY = os.environ.get("USTA_TRIAL_SIGN", "-")
TEAM = os.environ.get("USTA_TRIAL_TEAM", "")
if len(sys.argv) not in (3, 4) or sys.argv[-1] not in WORDS and len(sys.argv) == 4:
    sys.exit(USAGE)
shown = Path(sys.argv[2]).resolve()
shown.mkdir(parents=True, exist_ok=True)
trial = Trial(Path(sys.argv[1]).resolve(), shown, sys.argv[3] if len(sys.argv) == 4 else "en")
try:
    trial.goes()
finally:
    trial.ends()
print(f"UPDATE_OK {trial.seen} checks, {'signed for ' + TEAM if TEAM else 'signed by nobody'}")
