#!/usr/bin/env python3
import argparse
import functools
import io
import re
import subprocess
import sys
import tarfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORDS = "crates/ade-words/words"
READ_IN = "v0.8.0-beta.35"
TAG = re.compile(r"^v(\d+)\.(\d+)\.(\d+)-beta\.(\d+)$")
SPOKEN = re.compile(r"\b([a-z_][a-z0-9_]*)::(?=(?:r#)?([a-z_][a-z0-9_]*)\b)")
HEAD = "| Ключ | English | Русский | Қазақша | Было в {base} | Где |\n| - | - | - | - | - | - |"


def git_bytes(*args):
    done = subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True)
    if done.returncode:
        sys.exit(f"git {' '.join(args)}: {done.stderr.decode().strip()}")
    return done.stdout


def git(*args):
    return git_bytes(*args).decode()


@functools.cache
def words_at(tag):
    files = {}
    with tarfile.open(fileobj=io.BytesIO(git_bytes("archive", tag, WORDS))) as packed:
        for one in packed:
            if one.isfile() and one.name.endswith(".toml"):
                files[one.name.removeprefix(f"{WORDS}/")] = packed.extractfile(one).read().decode()
    return files


def flat(area, table):
    return {(area, key): said for key, said in table.items()}


def kazakh_at(tag):
    said = {}
    for file, text in words_at(tag).items():
        if file.startswith("kk/"):
            said |= flat(Path(file).stem, tomllib.loads(text))
    return said


def kazakh_here():
    said = {}
    for file in sorted((ROOT / WORDS / "kk").glob("*.toml")):
        said |= flat(file.stem, tomllib.loads(file.read_text(encoding="utf-8")))
    return said


def others(read):
    said = {}
    for area, text in read:
        for key, word in tomllib.loads(text).items():
            if isinstance(word, dict):
                said[(area, key)] = (word.get("en", ""), word.get("ru", ""))
    return said


def others_here():
    files = sorted((ROOT / WORDS).glob("*.toml"))
    return others((file.stem, file.read_text(encoding="utf-8")) for file in files)


def others_at(tag):
    files = words_at(tag).items()
    return others((Path(file).stem, text) for file, text in files if "/" not in file)


def releases_after(base):
    known = []
    for tag in git("tag", "--list", "v*").split():
        found = TAG.match(tag)
        if found:
            known.append((tuple(int(part) for part in found.groups()), tag))
    known.sort()
    order = [tag for _, tag in known]
    if base not in order:
        sys.exit(f"{base} is not here: git fetch origin tag {base} --no-tags")
    return order[order.index(base) + 1 :]


def first_release(key, said, told):
    first = None
    for tag, words in reversed(told):
        if words.get(key) != said:
            break
        first = tag
    return first


def places(wanted):
    found = {}
    for file in sorted((ROOT / "crates").rglob("*.rs")):
        inside = file.relative_to(ROOT / "crates")
        if "tests" in inside.parts or file.stem == "tests" or inside.parts[0] == "ade-words":
            continue
        for area, key in SPOKEN.findall(file.read_text(encoding="utf-8")):
            if (area, key) in wanted:
                found.setdefault((area, key), str(inside))
    return found


def written(said):
    if isinstance(said, dict):
        forms = ", ".join(f'{form} = "{text}"' for form, text in said.items())
        said = f"{{ {forms} }}"
    elif isinstance(said, list):
        said = " / ".join(written(one) for one in said)
    return str(said).replace("|", "\\|").replace("\n", "⏎")


def shown(tag):
    return TAG.match(tag) and ".".join(TAG.match(tag).groups()[:3]) or tag


def row(key, told, was, where):
    english, russian, kazakh = (written(one) for one in told)
    place = f"`{where}`" if where else "—"
    name = ".".join(key)
    return f"| `{name}` | {english} | {russian} | {kazakh} | {written(was)} | {place} |"


def listed(base):
    before, here, told = kazakh_at(base), kazakh_here(), others_here()
    tags = releases_after(base)
    releases = [(tag, kazakh_at(tag)) for tag in tags]
    changed = {key: said for key, said in here.items() if before.get(key) != said}
    meant_before = others_at(base)
    drifted = [
        key
        for key in here
        if key not in changed and key in meant_before and meant_before[key] != told.get(key)
    ]
    where = places(set(changed) | set(drifted))
    after = f"после {shown(tags[-1]) if tags else shown(base)}"
    sections = {shown(tag): [] for tag in tags} | {after: []}
    for key in sorted(changed):
        first = first_release(key, changed[key], releases)
        english, russian = told.get(key, ("", ""))
        line = row(key, (english, russian, changed[key]), before.get(key, ""), where.get(key))
        sections[shown(first) if first else after].append(line)
    kept = []
    for key in sorted(drifted):
        english, russian = told.get(key, ("", ""))
        was = " · ".join(written(one) for one in meant_before[key])
        kept.append(row(key, (english, russian, here[key]), was, where.get(key)))
    return sections, kept, sum(key in before for key in changed)


def page(base):
    sections, kept, turned = listed(base)
    filled = {name: rows for name, rows in sections.items() if rows}
    whole = sum(len(rows) for rows in filled.values())
    version = shown(base)
    lines = [
        "# Казахский: что прочитать носителю (Б-12)",
        "",
        f"Фраз: {whole}. Это всё, чего не было в {version} или что с тех пор звучит иначе; "
        f"изменены {turned}, остальные новые. Собрано `scripts/kazakh-to-read.py`, "
        f"коммит `{git('rev-parse', '--short', 'HEAD').strip()}`.",
        "",
        "Версия в заголовке раздела — первый выпуск, где фраза стоит в нынешнем виде. "
        "«Где» — файл кода, который её говорит; прочерк значит, что она говорится через "
        "общий список. Язык здесь никто не оценивал.",
        "",
        "В фигурных скобках стоят подстановки (`{name}`, `{n}`), их не переводить и не менять. "
        "`⏎` — перевод строки. Запись вида `{ one = \"…\", other = \"…\" }` — формы числа. "
        "Правку пишите рядом с ключом, например `settings.glass: …`.",
        "",
        "| Раздел | Фраз |",
        "| - | - |",
        *(f"| {name} | {len(rows)} |" for name, rows in filled.items()),
    ]
    if kept:
        lines.append(f"| казахский прежний, а английский или русский изменились | {len(kept)} |")
    for name, rows in filled.items():
        lines += ["", f"## {name}", "", HEAD.format(base=version), *rows]
    if kept:
        head = HEAD.format(base=version).replace("Было в", "Английский и русский в")
        title = "## Казахский прежний, а английский или русский изменились"
        lines += ["", title, "", head, *kept]
    return "\n".join(lines) + "\n"


def main():
    about = "The Kazakh phrases a native reader has not seen, as a list to read."
    asked = argparse.ArgumentParser(description=about)
    asked.add_argument("--since", default=READ_IN, help="the last release that was read")
    asked.add_argument("--out", type=Path, help="where to write; the screen without it")
    told = asked.parse_args()
    text = page(told.since)
    if told.out is None:
        sys.stdout.write(text)
        return
    told.out.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
