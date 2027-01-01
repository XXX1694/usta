import argparse
import re
import signal
import sys
from pathlib import Path

sys.dont_write_bytecode = True

import stage
from stage import Fell, Refused

ROOT = Path(__file__).resolve().parent.parent.parent
MAP = ROOT / ".claude/skills/verify-usta/references/features"
SHOTS = ROOT / "scripts/shots"
PROGRAM = ROOT / "target/debug/ade-ui"
PICTURES = ROOT / "target/shots"
LOOKS = ROOT / "crates/ade-ui/src/look/ready"
TONGUES = ROOT / "crates/ade-words/src/tongue.rs"
WHETHER_TO_BUILD = "--builds"
STANDARD_INPUT = "-"
NO_PICTURE = "No picture: "
ENDS = (signal.SIGHUP, signal.SIGINT, signal.SIGTERM)
EXAMPLES = """
examples:
  scripts/play.sh scene home
  scripts/play.sh scene chat 'key cmd-,' 'wait 1000' --size 1000x700 --tongue ru
  scripts/play.sh feature settings
  scripts/play.sh steps scripts/shots/asks.txt
  printf '# scene team\\nnext 4\\nwait 900\\n' | scripts/play.sh steps - --out /tmp/proof/team.png
  scripts/play.sh scene asking next 'wait 1200' --film
  scripts/play.sh list

The answer is the path of the picture, one line, after the paths of whatever else the orders wrote.
What every order answered stands beside it as <picture>.log. A play that fell ends with 1 and leaves
what the window showed at its end as <picture>.fell.png; with 2 nothing was played.
Nothing opens on the screen, and the run has a home and a store of its own that are gone afterwards,
also after ctrl-c, a hang-up or a kill.
Cargo builds Usta with the driver first, which takes a second when nothing changed.
An order is one line of the driver: key, click, type, move, scroll, wait, next, screenshot, record.
They are told in .claude/skills/verify-usta/SKILL.md.
"""


def features():
    listed = (MAP / "README.md").read_text().splitlines()
    return [line[3:].split("]")[0] for line in listed if line.startswith("- [")]


def looks():
    return sorted(file.stem for file in LOOKS.glob("*.toml"))


def tongues():
    return sorted(re.findall(r'Tongue::\w+ => "([a-z]{2})"', TONGUES.read_text()))


def one_of(kind, asked, known):
    if asked not in known:
        raise Refused(f"no {kind} '{asked}'. Known: {', '.join(known)}")
    return asked


def feature_of(asked):
    names = features()
    name = names[int(asked) - 1] if asked.isdigit() and 0 < int(asked) <= len(names) else asked
    one_of("feature", name, names)
    steps = SHOTS / "map" / f"{name}.txt"
    if not steps.exists():
        told = (MAP / f"{name}.md").read_text().splitlines()
        why = [line[len(NO_PICTURE) :] for line in told if line.startswith(NO_PICTURE)]
        raise Refused(f"the feature '{name}' has no picture: {' '.join(why) or 'the map does not say why'}")
    return name, steps


def asked_for(told):
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument("--size", default="1440x900", help="the window in points, 1440x900")
    common.add_argument("--tongue", default="en", help=f"one of: {', '.join(tongues())}")
    common.add_argument("--look", default="black", help=f"one of: {', '.join(looks())}")
    common.add_argument("--out", default=str(PICTURES), help="a folder, or the file of the picture (.png)")
    common.add_argument("--program", help="an ade-ui built with the driver, played as it is")
    common.add_argument("--as-it-is", action="store_true", help="play target/debug/ade-ui without building it first")
    common.add_argument("--patience", type=int, metavar="seconds",
                        help=f"how long one start may take: {stage.A_PLAY}, and {stage.A_FILM} when it records a film")
    common.add_argument("--film", action="store_true", help="record the orders into a film beside the picture")
    common.add_argument("--set", action="append", default=[], metavar="NAME=value",
                        help="one more word for the stage, as USTA_CROWD=4 or USTA_STAGE_SERVICES=fell")
    parser = argparse.ArgumentParser(
        prog="scripts/play.sh",
        description="Opens Usta without a window, plays something in it and answers with the picture.",
        epilog=EXAMPLES,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    kinds = parser.add_subparsers(dest="kind", required=True)
    scene = kinds.add_parser("scene", parents=[common], help="one state of the demo, then orders if any")
    scene.add_argument("name")
    scene.add_argument("orders", nargs="*")
    feature = kinds.add_parser("feature", parents=[common], help="the scenario of one feature of the map")
    feature.add_argument("name", help="its name or its number in the list of the map")
    feature.add_argument("orders", nargs="*")
    steps = kinds.add_parser("steps", parents=[common], help="a file of orders, or - for the standard input")
    steps.add_argument("file")
    steps.add_argument("--scene", help="where it plays, when the file does not begin with `# scene`")
    kinds.add_parser("list", help="the features and the scenes that can be played")
    return parser.parse_args(told)


def play_of(asked, reads=sys.stdin.read):
    if asked.kind == "scene":
        return stage.Play(asked.name, "", scene=asked.name, more=asked.orders)
    if asked.kind == "feature":
        name, steps = feature_of(asked.name)
        return stage.Play(name, steps.read_text(), more=asked.orders)
    if asked.file == STANDARD_INPUT:
        return stage.Play("steps", reads(), scene=asked.scene)
    file = Path(asked.file)
    if not file.is_file():
        raise Refused(f"no file of orders at {file}")
    return stage.Play(file.stem, file.read_text(), scene=asked.scene)


def listed():
    scenes = stage.scenes(stage.program_at(PROGRAM), {})
    print("features, played by `scripts/play.sh feature <name or number>`:")
    for number, name in enumerate(features(), 1):
        has_one = (SHOTS / "map" / f"{name}.txt").exists()
        print(f"{number:>3} {name}" + ("" if has_one else " (no picture)"))
    print("scenes, played by `scripts/play.sh scene <name>`:")
    print("    " + ", ".join(scenes))


def checked(asked):
    if not re.fullmatch(r"[1-9]\d{2,3}x[1-9]\d{2,3}", asked.size):
        raise Refused(f"no size '{asked.size}'. A size is the width and the height in points, as 1440x900")
    one_of("tongue", asked.tongue, tongues())
    one_of("look", asked.look, looks())
    asked.set = stage.words_of(asked.set, "--set")


def wants_a_build(told):
    if {"-h", "--help"} & set(told):
        return False
    asked = asked_for(told)
    if asked.kind == "list":
        return True
    checked(asked)
    if asked.kind != "steps" or asked.file != STANDARD_INPUT:
        play_of(asked)
    return not (asked.program or asked.as_it_is)


def main(told):
    if told[:1] == [WHETHER_TO_BUILD]:
        return print("yes" if wants_a_build(told[1:]) else "no")
    asked = asked_for(told)
    if asked.kind == "list":
        return listed()
    checked(asked)
    play = play_of(asked)
    program = stage.program_at(Path(asked.program)) if asked.program else stage.kept(stage.program_at(PROGRAM))
    if play.scene:
        one_of("scene", play.scene, stage.scenes(program, {**play.words, **asked.set}))
    out = Path(asked.out).absolute()
    picture = out if out.suffix == ".png" else out / asked.tongue / asked.look / f"{play.name}-{asked.size}.png"
    made = stage.played(play, program, picture, asked)
    print("\n".join(str(file) for file in made))


def stopped(by, _):
    for end in ENDS:
        signal.signal(end, signal.SIG_IGN)
    sys.exit(128 + by)


if __name__ == "__main__":
    for end in ENDS:
        if signal.getsignal(end) != signal.SIG_IGN:
            signal.signal(end, stopped)
    try:
        main(sys.argv[1:])
    except (Refused, Fell) as said:
        print(f"play: {said}", file=sys.stderr)
        sys.exit(said.code)
