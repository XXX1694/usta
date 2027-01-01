import contextlib
import json
import os
import re
import shutil
import signal
import subprocess
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SHOTS = ROOT / "scripts/shots"
ROOMS = "/tmp"
STORY = "minute"
BUILD = "cargo build -p ade-ui --features driver"
PNG = b"\x89PNG\r\n\x1a\n"
OPENS = "wait 2500"
IS_LEFT_ALONE, CHOOSES_THE_PROJECT, HAS_COME_TO_REST = "wait 6000", "click id:home-start", "wait 3000"
ASIDE = "move 1 1"
COMES_TO_REST = "wait 1300"
RECORDS = "record start"
NO_DRIVER = "this build has no driver"
ASKS_FOR_A_SCENE = "needs one of: "
NO_METAL = "not implemented"
SYSTEM = "/usr/bin:/bin:/usr/sbin:/sbin"
WHO_COMMITS = "[user]\n\tname = Ada\n\temail = ada@example.invalid\n"
A_PLAY, A_FILM = 120, 300
LONGER_THAN_THE_PATIENCE = 5
FELL = ".fell.png"
ENDS = (signal.SIGHUP, signal.SIGINT, signal.SIGTERM)
OF_THE_STAGE = re.compile(r"USTA_[A-Z_]+=\S*")
IN_COLOUR = re.compile(rb"\x1b\[[0-9;]*m")
LAST_LINES = 12
A_LONG_LINE = 240
A_LONG_ANSWER = 600
A_SHORT_ANSWER = 60


class Refused(Exception):
    code = 2


class Fell(Exception):
    code = 1


def lines_in(text):
    return [line.strip() for line in text.splitlines()]


def orders_in(text):
    return [line for line in lines_in(text) if line and not line.startswith("#")]


def answer_in(line):
    with contextlib.suppress(ValueError):
        answer = json.loads(line)
        return answer if isinstance(answer, dict) else {}
    return {}


def lines_of(orders):
    return "\n".join(orders) + "\n"


def words_of(pairs, where):
    for pair in pairs:
        if not OF_THE_STAGE.fullmatch(pair):
            raise Refused(f"{where} takes words of the stage as USTA_NAME=value, not `{pair}`")
    return dict(pair.split("=", 1) for pair in pairs)


class Play:
    def __init__(self, name, text, scene=None, more=()):
        lines = lines_in(text)

        def after(word):
            return [line[len(word) + 3 :] for line in lines if line.startswith(f"# {word} ")]

        told = (after("scene") or [None])[0]
        self.name = name
        self.scene = scene or told
        self.ground = (after("ground") or [None])[0]
        if scene and told and scene != told:
            raise Refused(f"the orders begin with `# scene {told}`, and --scene says {scene}")
        if self.scene and self.ground:
            raise Refused("the orders name a scene and a ground: they play on one of the two")
        if not (self.scene or self.ground):
            raise Refused(
                "the orders do not say where they play: begin them with `# scene <name>`, or pass --scene <name>"
            )
        self.words = words_of(" ".join(after("env")).split(), "`# env`")
        self.first = (after("first") or [None])[0]
        self.prefs = (after("prefs") or [None])[0]
        self.tips = any(line.startswith("# tips") for line in lines)
        self.points = "# points" in lines
        self.stays = "# stays" in lines
        self.orders = orders_in(text) + list(more)

    def script(self, picture, film):
        stem = str(picture.with_suffix(""))
        orders = [order.replace("@OUT@", stem) for order in self.orders]
        if film:
            orders = [f"{RECORDS} {stem}.mp4", *orders, "record stop"]
        chosen = [CHOOSES_THE_PROJECT] if self.ground else []
        before = [] if self.stays else [IS_LEFT_ALONE, *chosen, HAS_COME_TO_REST]
        aside = [] if self.points else [ASIDE]
        return lines_of([OPENS, *before, *orders, *aside, COMES_TO_REST, f"screenshot {picture}", "quit"])

    def is_filmed(self):
        return any(order.startswith(RECORDS) for order in self.orders)


def program_at(path):
    path = path.absolute()
    if not (path.is_file() and os.access(path, os.X_OK)):
        raise Refused(f"no program at {path}. Build it: {BUILD}")
    return path


def kept(program):
    mine = program.parent.parent / "play" / program.name
    new, old = program.stat(), mine.stat() if mine.exists() else None
    if not old or (old.st_size, old.st_mtime_ns) != (new.st_size, new.st_mtime_ns):
        mine.parent.mkdir(exist_ok=True)
        fresh = mine.with_name(f"{mine.name}.{os.getpid()}")
        try:
            os.link(program, fresh)
        except OSError:
            shutil.copy2(program, fresh)
        os.replace(fresh, mine)
    return mine


@contextlib.contextmanager
def not_stopped_halfway():
    before = signal.pthread_sigmask(signal.SIG_BLOCK, ENDS)
    try:
        yield
    finally:
        signal.pthread_sigmask(signal.SIG_SETMASK, before)


@contextlib.contextmanager
def room():
    made = []
    try:
        with not_stopped_halfway():
            made.append(tempfile.mkdtemp(prefix="usta-play-", dir=ROOMS))
        yield Path(made[0]).resolve()
    finally:
        for here in made:
            shutil.rmtree(here, ignore_errors=True)


def sealed(here, home):
    (here / "tmp").mkdir(exist_ok=True)
    home.mkdir(parents=True, exist_ok=True)
    if not (home / ".gitconfig").exists():
        (home / ".gitconfig").write_text(WHO_COMMITS)
    return {
        "HOME": str(home),
        "USER": "ada",
        "LOGNAME": "ada",
        "SHELL": "/bin/zsh",
        "LANG": "en_US.UTF-8",
        "TMPDIR": str(here / "tmp"),
        "PATH": SYSTEM,
        "USTA_NOT_COUNTED": "1",
    }


def scenes(program, words):
    with room() as here:
        around = {**sealed(here, here / "home"), **words}
        asked = [str(program), "--scene"]
        try:
            with not_stopped_halfway():
                said = subprocess.run(asked, env=around, capture_output=True, text=True, timeout=A_SHORT_ANSWER)
            told = said.stderr
        except subprocess.TimeoutExpired:
            told = f"nothing in {A_SHORT_ANSWER} s"
    if ASKS_FOR_A_SCENE not in told:
        raise Refused(f"{program} does not say which scenes it has. Is it ade-ui? It said: {told.strip()[:300]}")
    named = told.split(ASKS_FOR_A_SCENE, 1)[1].splitlines()[0]
    return [*named.split(", "), STORY]


def staged(play, here):
    if play.scene:
        where = ["--demo"] if play.scene == STORY else ["--demo", "--scene", play.scene]
        return where, sealed(here, here / "home")
    grounds = sorted(file.stem for file in (SHOTS / "ground").glob("*.sh"))
    if play.ground not in grounds:
        raise Refused(f"no ground '{play.ground}'. Known: {', '.join(grounds)}")
    place = here / "place"
    place.mkdir()
    maker = [str(SHOTS / "ground" / f"{play.ground}.sh"), str(place)]
    with not_stopped_halfway():
        made = subprocess.run(maker, capture_output=True, text=True)
    if made.returncode != 0:
        raise Fell(f"the ground '{play.ground}' was not made: {made.stderr.strip()[-600:]}")
    if play.prefs:
        (place / "settings.json").write_text(play.prefs + "\n")
    around = sealed(here, place / "home")
    around["PATH"] = f"{place / 'home/.local/bin'}:{SYSTEM}"
    around["USTA_DRIVER_FOLDER"] = str(place / play.ground)
    around["USTA_HOST"] = "0"
    return ["--data", str(place / "usta.db")], around


def with_a_film(around, here):
    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg:
        raise Refused("a film needs ffmpeg on the PATH: brew install ffmpeg")
    (here / "bin").mkdir()
    (here / "bin/ffmpeg").symlink_to(ffmpeg)
    around["PATH"] = f"{around['PATH']}:{here / 'bin'}"


def started(program, where, around, script, patience, told):
    begun = []

    def left_to_itself():
        signal.pthread_sigmask(signal.SIG_UNBLOCK, ENDS)
        signal.alarm(patience + LONGER_THAN_THE_PATIENCE)

    with open(told, "ab") as heard:
        try:
            with not_stopped_halfway():
                usta = subprocess.Popen(
                    [str(program), *where],
                    cwd=ROOT,
                    env={**around, "USTA_SCRIPT": str(script)},
                    stdin=subprocess.DEVNULL,
                    stdout=heard,
                    stderr=subprocess.STDOUT,
                    start_new_session=True,
                    preexec_fn=left_to_itself,
                )
                begun.append(usta)
            return usta.wait(timeout=patience)
        except subprocess.TimeoutExpired:
            return None
        finally:
            for usta in begun:
                with contextlib.suppress(ProcessLookupError, PermissionError):
                    os.killpg(usta.pid, signal.SIGKILL)
                usta.wait()


def heard_in(told):
    return IN_COLOUR.sub(b"", told.read_bytes()).decode(errors="replace")


def last_of(told):
    said = heard_in(told).splitlines()
    return "\n".join(f"    {line[:A_LONG_LINE]}" for line in said[-LAST_LINES:])


def judged(ended, told, patience, log):
    said = heard_in(told).splitlines()
    if any(NO_DRIVER in line for line in said):
        raise Refused(
            "this build of Usta has no driver: another cargo build or test replaced the program. "
            f"Build it: {BUILD}"
        )
    log.write_bytes(IN_COLOUR.sub(b"", told.read_bytes()))
    if ended is None:
        raise Fell(
            f"Usta did not answer in {patience} s and was stopped. A `wait` passes on the clock of the script, "
            "a `rest` on the wall: a long play gets more with --patience <seconds>. "
            f"The last it said:\n{last_of(told)}\nAll of it: {log}"
        )
    for line in said:
        answer = answer_in(line) if line.startswith("{") else {}
        if answer.get("ok") is False:
            error = str(answer.get("error"))[:A_LONG_ANSWER]
            mac = " A picture needs a Mac: without Metal the driver plays and cannot draw." * (NO_METAL in error)
            raise Fell(f"the order `{answer.get('line')}` failed: {error}.{mac} What every order answered: {log}")
    if ended != 0:
        raise Fell(f"Usta ended with {ended} and not with 0. The last it said:\n{last_of(told)}\nAll of it: {log}")


def dressed(play, here, asked, film):
    door = here / "s"
    where, around = staged(play, here)
    motion = "whole" if film else "reduced"
    around.update({"USTA_TONGUE": asked.tongue, "USTA_LOOK": asked.look, "USTA_MOTION": motion})
    around.update({**play.words, **asked.set})
    around.update({"GPUI_KIT_DRIVER": f"socket:{door}", "GPUI_KIT_DRIVER_SIZE": asked.size})
    if film:
        with_a_film(around, here)
    return where, around


def patience_of(asked, filmed):
    return asked or (A_FILM if filmed else A_PLAY)


def played(play, program, picture, asked):
    if re.search(r"\s", str(picture)):
        raise Refused(
            f"the driver reads the path of a picture as one word, and `{picture}` has a space in it: "
            "choose another --out"
        )
    log, fallen = picture.with_suffix(".log"), picture.with_suffix(FELL)
    picture.parent.mkdir(parents=True, exist_ok=True)
    for old in (picture, log, fallen):
        old.unlink(missing_ok=True)
    began = time.time()
    filmed = asked.film or play.is_filmed()
    patience = patience_of(asked.patience, filmed)
    with room() as here:
        where, around = dressed(play, here, asked, filmed)
        told, script = here / "told", here / "script.txt"

        def starts(orders, more):
            script.write_text(orders)
            ended = started(program, where, {**around, **more}, script, patience, told)
            judged(ended, told, patience, log)

        if play.first:
            first = SHOTS / "first" / f"{play.first}.txt"
            if not first.is_file():
                raise Refused(f"the orders ask for a first start `{play.first}`, and there is no {first}")
            starts(lines_of([OPENS, *orders_in(first.read_text()), "quit"]), {})
        try:
            starts(play.script(picture, asked.film), {"USTA_TIPS": "1"} if play.tips else {})
        except Fell as said:
            if not picture.is_file():
                raise
            picture.replace(fallen)
            raise Fell(f"{said}\nWhat the window showed at the end: {fallen}") from None
        if not (picture.is_file() and picture.read_bytes()[: len(PNG)] == PNG):
            raise Fell(
                f"Usta ended well and left no picture at {picture}. Do the orders end it before their end, "
                f"with `quit`? The last it said:\n{last_of(told)}\nAll of it: {log}"
            )
    written = [file for file in picture.parent.glob(f"{picture.stem}*") if file.stat().st_mtime >= began - 1]
    return [*sorted(file for file in written if file not in (picture, log)), picture]
