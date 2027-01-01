import argparse
import subprocess
import sys
from pathlib import Path

sys.dont_write_bytecode = True

import the_map
from the_map import CannotWalk

ROOT = Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "target/map-walk"
BASE = "origin/beta"
PLAN, FINISH = "plan", "finish"
TO_RUN = "cargo.txt"
TABLE = "table.md"
AT_MOST_NAMED = 3
AT_MOST_UNNAMED = 12
EXAMPLES = """
examples:
  scripts/map-walk.sh                    what this branch changed since it left origin/beta
  scripts/map-walk.sh 9650f8e06          what changed since that commit
  scripts/map-walk.sh --quick            only the table of what is touched: nothing is built or played
  scripts/map-walk.sh --only home chat   these features, whatever changed
  scripts/map-walk.sh --all              every feature of the map

It ends with 0 when the map and the code agree, with 1 when they disagree, with 2 when it could not walk.
The table is also written to <out>/table.md, the pictures to <out>/pictures, what cargo said to <out>/*.log.
How an agent repairs what it finds: .claude/skills/verify-usta/references/daily-walk.md
"""


def git(*asked):
    told = subprocess.run(["git", *asked], cwd=ROOT, capture_output=True, text=True)
    if told.returncode != 0:
        raise CannotWalk(f"git {' '.join(asked)}: {told.stderr.strip()}")
    return told.stdout.strip()


def asked_for(told):
    parser = argparse.ArgumentParser(
        prog="scripts/map-walk.sh",
        description="Compares the feature map with the code that changed, replays and tests what was touched.",
        epilog=EXAMPLES,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument("since", nargs="?", help=f"a commit; without one, where this branch left {BASE}")
    parser.add_argument("--all", action="store_true", help="every feature, whatever changed")
    parser.add_argument("--only", nargs="+", default=[], metavar="feature", help="these features, whatever changed")
    parser.add_argument("--quick", action="store_true", help="build, play and test nothing")
    parser.add_argument("--out", default=str(OUT), help="the folder of the table, the pictures and the logs")
    return parser.parse_args(told)


def changed_since(since):
    git("cat-file", "-e", f"{since}^{{commit}}")
    tracked = git("diff", "--name-only", since).splitlines()
    new = git("ls-files", "--others", "--exclude-standard").splitlines()
    return sorted(set(tracked + new))


def sources_at(since):
    told = subprocess.run(["git", "show", f"{since}:{the_map.SOURCES}"], cwd=ROOT, capture_output=True, text=True)
    return told.stdout if told.returncode == 0 else ""


def shortly(paths):
    short = [path[len("crates/") :] if path.startswith("crates/") else path for path in paths]
    more = f" and {len(short) - AT_MOST_NAMED} more" if len(short) > AT_MOST_NAMED else ""
    return f"{len(short)}: " + ", ".join(f"`{path}`" for path in short[:AT_MOST_NAMED]) + more


def row_of(one):
    beside = [path for path in one.changed if path != one.file]
    what = shortly(beside) if beside else ("only its file of the map" if one.map_changed else "asked for")
    its_file = "changed" if one.map_changed else "as it was"
    says = "<br>".join(one.disagrees)
    return f"| {one.name} | {what} | {its_file} | {one.played} | {one.tested} | {says} |"


def table_of(walked, unnamed, whole, head):
    lines = [f"# The feature map against the code: {head}", ""]
    lines += ["| Feature | Changed | Its file of the map | Played | Tests | The map and the code disagree |"]
    lines += ["| - | - | - | - | - | - |"]
    lines += [row_of(one) for one in walked] or ["| none | nothing of a feature changed | | | | |"]
    lines += ["", f"The map as a whole (`{the_map.WHOLE}`): {whole.told}"]
    lines += [f"- `{name}`: {said}" for name, said in whole.failed]
    if unnamed:
        lines += ["", f"Changed sources that no feature of the map names ({len(unnamed)}):"]
        lines += [f"- `{path}`" for path in unnamed[:AT_MOST_UNNAMED]]
        lines += [f"- and {len(unnamed) - AT_MOST_UNNAMED} more"] * (len(unnamed) > AT_MOST_UNNAMED)
    return lines


def main(step, told):
    asked = asked_for(told)
    out = Path(asked.out).absolute()
    out.mkdir(parents=True, exist_ok=True)
    features = the_map.features()
    for name in asked.only:
        if name not in features:
            raise CannotWalk(f"no feature '{name}'. Known: {', '.join(features)}")
    since = asked.since or git("merge-base", "HEAD", BASE)
    changed = changed_since(since)
    rewritten = the_map.rewritten_since(sources_at(since)) if the_map.SOURCES in changed else set()
    for feature in features.values():
        feature.touched_by(changed, rewritten)
    chosen = asked.all or asked.only
    walked = [one for one in features.values() if asked.all or one.name in asked.only or (one.changed and not chosen)]
    if step == PLAN:
        to_run = [] if asked.quick else the_map.cargo_for(walked)
        (out / TO_RUN).write_text("".join(f"{log} {words}\n" for log, words in to_run))
        print(out)
        return 0
    named = {path for feature in features.values() for path in feature.changed}
    unnamed = [path for path in changed if the_map.is_a_source(path) and path not in named]
    whole = the_map.Whole()
    if not asked.quick:
        whole.compared(out)
        the_map.built(walked, out)
        for feature in walked:
            feature.replayed(out)
        the_map.tested(walked, out)
    disagree = len(whole.failed) + sum(len(one.disagrees) for one in walked)
    head = f"{since[:9]}..{git('rev-parse', '--short=9', 'HEAD')}, {len(changed)} files changed"
    places = "one place" if disagree == 1 else f"{disagree} places"
    verdict = f"they disagree in {places}" if disagree else "they agree"
    quick = ": nothing was built, played or tested (--quick)" if asked.quick else ""
    lines = [*table_of(walked, unnamed, whole, head), "", f"Result: {verdict}{quick}."]
    (out / TABLE).write_text("\n".join(lines) + "\n")
    print("\n".join(lines))
    return 1 if disagree else 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1], sys.argv[2:]))
    except CannotWalk as said:
        print(f"map-walk: {said}", file=sys.stderr)
        sys.exit(2)
