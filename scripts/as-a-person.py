import contextlib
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

sys.dont_write_bytecode = True

from person import night, pixels, pretended, start

ROOT = Path(__file__).resolve().parent.parent
USAGE = "usage: as-a-person.py <ade-ui with the driver> <folder for pictures> [part]..."
WIDTH, HEIGHT = 1440, 900
HERE, OFFERED = 9730, 9731
HOST = "usta-host"
TASK = "Count the lanterns"
ROLES = [
    "button",
    "cell",
    "checkbox",
    "document",
    "group",
    "heading",
    "image",
    "label",
    "link",
    "listboxoption",
    "listitem",
    "menuitem",
    "radiobutton",
    "row",
    "status",
    "switch",
    "tab",
    "treeitem",
]


class NotThere(Exception):
    pass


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

    def does(self, *lines):
        for line in lines:
            told = self.says(line)
            if not told.get("ok"):
                raise NotThere(f"{line}: {told.get('error')}")

    def found(self, selector):
        return self.says(f"find {selector}").get("elements") or []

    def labels(self, selector):
        return [told.get("label") or told.get("value") or "" for told in self.found(selector)]

    def presses(self, selector):
        for _ in range(12):
            found = self.found(selector)
            if not found:
                raise NotThere(f"{selector} is not in the window")
            below = found[0]["bounds"]["y"] - HEIGHT / 2
            if found[0].get("visible") and abs(below) < HEIGHT / 2 - 60:
                break
            self.does(f"scroll {WIDTH * 0.6:.0f} {HEIGHT / 2:.0f} 0 {-below:.0f}", "wait 300")
        self.does(f"click {selector}")

    def words(self):
        return [label for role in ROLES for label in self.labels(f"role:{role}") if label]


class Person:
    def __init__(self, program, pictures):
        self.program, self.pictures = program, pictures
        self.room = Path(tempfile.mkdtemp(prefix="usta-person-", dir="/tmp")).resolve()
        self.home = self.room / "home"
        self.data = self.room / "data" / "usta.db"
        self.project = self.home / "Work" / "harbour"
        self.app = self.room / "Apps" / "Usta.app"
        self.world = pretended.World(self.home, self.project)
        self.page = pretended.Page(VERSION, OFFERED)
        self.window = Window(self.room / "door")
        self.silent, self.seen, self.process = [], 0, None

    def settles(self):
        self.world.stands()
        self.data.parent.mkdir(parents=True)
        kept = {"release_asked_at": 1, "release_seen": f"{VERSION}-beta.{HERE}"}
        (self.data.parent / "layout.json").write_text(json.dumps(kept))
        (self.data.parent / "settings.json").write_text(json.dumps({"updates_itself": False}))
        program = self.app / "Contents" / "MacOS" / "Usta"
        program.parent.mkdir(parents=True)
        shutil.copy(self.program, program)
        shutil.copy(self.program.with_name(HOST), program.with_name(HOST))
        info = subprocess.run(
            [str(ROOT / "scripts/release/info-plist.sh"), VERSION, str(HERE)],
            check=True,
            capture_output=True,
            text=True,
        )
        (self.app / "Contents" / "Info.plist").write_text(info.stdout)
        signs = ["codesign", "--force", "--timestamp=none", "--sign", "-", str(self.app)]
        subprocess.run(signs, check=True, capture_output=True)

    def opens(self):
        environment = {
            "HOME": str(self.home),
            "USER": "ada",
            "LOGNAME": "ada",
            "SHELL": "/bin/zsh",
            "LANG": "en_US.UTF-8",
            "TMPDIR": os.environ.get("TMPDIR", "/tmp"),
            "PATH": f"{self.world.programs}:/usr/bin:/bin:/usr/sbin:/sbin",
            "GPUI_KIT_DRIVER": f"socket:{self.window.door}",
            "GPUI_KIT_DRIVER_SIZE": f"{WIDTH}x{HEIGHT}",
            "USTA_DRIVER_UPDATES": self.page.home,
            "USTA_NOT_COUNTED": "1",
            "USTA_TONGUE": "en",
        }
        self.window.door.unlink(missing_ok=True)
        words = [self.app / "Contents/MacOS/Usta", "--data", self.data, self.project]
        log = open(self.pictures / "usta.log", "a")
        self.process = subprocess.Popen(
            words, cwd=self.home, env=environment, stdout=log, stderr=log, start_new_session=True
        )
        threading.Thread(target=self.process.wait, daemon=True).start()
        end = time.monotonic() + 90
        while not self.window.is_open():
            if time.monotonic() > end or self.process.poll() is not None:
                sys.exit("FAILED: Usta did not open its window")
            time.sleep(0.2)
        while not self.runs(self.app / "Contents" / "MacOS" / HOST):
            if time.monotonic() > end:
                sys.exit("FAILED: Usta runs without its host, nobody starts it so")
            time.sleep(0.2)
        print(f"open: Usta {VERSION} beside its host", flush=True)

    def runs(self, program):
        found = subprocess.run(["pgrep", "-f", str(program)], capture_output=True, text=True)
        return [int(number) for number in found.stdout.split()]

    def shoot(self, name):
        with contextlib.suppress(NotThere, OSError, ValueError):
            self.window.does("wait 400", f"screenshot {self.pictures / name}.png")

    def asks(self, name, looks, word, seconds=45, acts=()):
        self.seen += 1
        named = f"{self.seen:02}-{name}"
        wanted, last, trouble = re.compile(word), [], None
        end = time.monotonic() + seconds
        try:
            early = [label for label in looks() if wanted.search(label)]
            if acts and early:
                raise NotThere(f"it said so before anybody asked: {early[0]}")
            self.acts(*acts)
            while time.monotonic() < end:
                last = looks()
                found = [label for label in last if wanted.search(label)]
                if found:
                    self.shoot(named)
                    print(f"ok {name}: {found[0]}", flush=True)
                    return True
                time.sleep(0.25)
        except (NotThere, OSError, ValueError) as error:
            trouble = str(error)
        self.shoot(named)
        self.silent.append(name)
        shown = trouble or f"the window says {[label for label in last if label][:12]}"
        print(f"SILENT {name}: waited {seconds} s for /{word}/, {shown}", flush=True)
        with contextlib.suppress(OSError, ValueError):
            (self.pictures / f"{named}.txt").write_text("\n".join(self.window.words()))
        return False

    def acts(self, *acts):
        for act in acts:
            act() if callable(act) else self.window.does(act)

    def pressed(self, selector):
        return lambda: self.window.presses(selector)

    def of(self, selector):
        return lambda: self.window.labels(selector)

    def leaves(self, *keys):
        with contextlib.suppress(NotThere, OSError, ValueError):
            self.window.does(*[f"key {key}" for key in keys], "wait 300")

    def finds_in_the_palette(self, typed):
        return ["key cmd-k", "wait 400", f"type {typed}", "wait 600"]

    def signs_in(self):
        title = self.of("id:welcome-title")
        self.asks("claude-signed-out", title, "^Sign in to Claude$", 60)
        self.world.claude_is("expired")
        self.asks("claude-expired", title, "^Sign in to Claude again$", 60)
        self.world.claude_is("in")
        self.until("Claude is signed in", lambda: not title())
        acts = ["key cmd-n", "wait 900", f"type {TASK}", "wait 600", "click id:new-session-start"]
        self.asks("claude-signed-in", self.window.words, TASK, 60, acts)

    def until(self, what, is_so, seconds=60):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            with contextlib.suppress(OSError, ValueError):
                if is_so():
                    return
            time.sleep(0.25)
        print(f"waited {seconds} s in vain: {what}", flush=True)

    def asks_github(self):
        with contextlib.suppress(NotThere):
            self.window.does("key cmd-,", "wait 900")
        check = [self.pressed("id:connection-way-GitHub")]
        self.asks("github", self.of("id:connection-GitHub"), pretended.LOGIN, 45, check)
        check = [self.pressed("id:connections-check")]
        server = self.of(f"id:connection-mcp-{pretended.SERVER}")
        self.asks("claude-servers", server, f"{pretended.SERVER}.*Connected", 45, check)
        self.leaves("escape")

    def asks_docker(self):
        acts = ["key cmd-shift-v", "wait 900", "click label:Services within=preview-surfaces"]
        for service, port in pretended.SERVICES.items():
            row = self.of(f"id:service-{service}")
            self.asks(f"docker-{service}", row, rf"^{service}, .*{port}", 45, acts)
            acts = []

    def asks_for_servers(self):
        acts = self.finds_in_the_palette("ssh")
        rows = self.of("role:listboxoption")
        self.asks("servers", rows, f"Terminal on {pretended.HOST}", 30, acts)
        self.leaves("escape", "escape")

    def asks_the_language_server(self):
        acts = [*self.finds_in_the_palette("tide.py"), "key enter", "wait 1200"]
        acts.append(self.pressed("id:code-act-0"))
        said = self.of("id:code-saying")
        self.asks("language-server", said, pretended.MISTAKE, 60, acts)
        self.leaves("cmd-e")

    def sees_the_page(self):
        found = self.window.found("id:preview-picture")
        if not found:
            return []
        picture = self.room / "page.png"
        self.window.does(f"screenshot {picture}")
        share = pixels.share(picture, found[0]["bounds"], WIDTH, pretended.COLOUR)
        return [f"{share:.0%} of the page is {pretended.COLOUR}"]

    def asks_for_the_page(self):
        acts = ["key cmd-r", "wait 1200", self.pressed("id:fault-main-server")]
        self.asks("page-address", self.of("id:bar-port"), str(pretended.PORT), 60, acts)
        coloured = rf"^([3-9]\d|100)% of the page is {pretended.COLOUR}$"
        self.asks("page", self.sees_the_page, coloured, 90)

    def asks_for_an_update(self):
        cell = self.of("id:bar-version")
        self.asks("update", cell, rf"\({OFFERED}\), New version", 60)

    def works_by_night(self):
        night.Night(self).goes()
        start.Start(self).goes()

    def goes(self, only):
        parts = {
            "claude": self.signs_in,
            "update": self.asks_for_an_update,
            "github": self.asks_github,
            "docker": self.asks_docker,
            "servers": self.asks_for_servers,
            "page": self.asks_for_the_page,
            "language": self.asks_the_language_server,
            "night": self.works_by_night,
        }
        if unknown := set(only) - set(parts):
            sys.exit(f"FAILED: no part {', '.join(unknown)}, there are {', '.join(parts)}")
        for name, goes in parts.items():
            if not only or name in only:
                goes()

    def closes(self):
        if self.process:
            with contextlib.suppress(OSError, ValueError):
                self.window.says("quit")
            self.until("Usta is gone", lambda: self.process.poll() is not None, 10)
        for own in self.runs(self.room):
            with contextlib.suppress(ProcessLookupError):
                os.kill(own, signal.SIGTERM)
        self.until("nobody is left", lambda: not self.runs(self.room), 10)

    def ends(self):
        self.closes()
        for log in self.data.parent.glob("usta-logs/*.log"):
            shutil.copy(log, self.pictures / f"journal-{log.name}")
        if self.world.asked.exists():
            shutil.copy(self.world.asked, self.pictures / "asked.txt")
        for own in self.runs(self.room):
            with contextlib.suppress(ProcessLookupError):
                os.kill(own, signal.SIGKILL)
        shutil.rmtree(self.room, ignore_errors=True)


def asked_of_git(*words):
    told = subprocess.run(["git", "-C", str(ROOT), *words], capture_output=True, text=True)
    return told.stdout.strip() if told.returncode == 0 else None


def walk_report():
    commit = asked_of_git("rev-parse", "HEAD")
    if not commit:
        return None
    report = ROOT / "target" / "walked" / f"{commit}.txt"
    report.unlink(missing_ok=True)
    return report if asked_of_git("status", "--porcelain") == "" else None


manifest = (ROOT / "Cargo.toml").read_text()
VERSION = re.search(r'^version = "(.*)"', manifest, re.M).group(1)
if len(sys.argv) < 3:
    sys.exit(USAGE)
shown = Path(sys.argv[2]).resolve()
shown.mkdir(parents=True, exist_ok=True)
program = Path(sys.argv[1]).resolve()
if not program.with_name(HOST).is_file():
    sys.exit(f"FAILED: {HOST} does not lie beside {program.name}: cargo build -p ade-ui -p ade-host --features ade-ui/driver")
report = walk_report()
person = Person(program, shown)
try:
    person.settles()
    person.opens()
    person.goes(sys.argv[3:])
finally:
    person.ends()
if person.silent:
    sys.exit(f"PERSON_SILENT {len(person.silent)} of {person.seen}: {', '.join(person.silent)}")
if report and not sys.argv[3:]:
    report.parent.mkdir(parents=True, exist_ok=True)
    report.write_text("result         passed\n")
print(f"PERSON_OK {person.seen} answers seen in the window")
