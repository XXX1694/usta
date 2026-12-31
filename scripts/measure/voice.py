import gzip
import hashlib
import re
import subprocess
import sys
import tempfile
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
KEPT = Path(sys.argv[1])
PACKS = (ROOT / "crates/ade-voice/src/pack.rs").read_text()
WEIGHTS = "https://huggingface.co/TelegramMessenger/TinyASR/resolve/"
CASES = {
    "the test program alone": "a_language_is_known_by_its_code",
    "one pack and the ear, Russian": "words_stand_there_while_the_person_still_speaks",
    "both packs and the ear, Russian and Kazakh": "after_a_pause_the_next_sentence_may_be_in_another_language",
}


def fetches(models):
    rev = re.search(r'WEIGHTS_REV: &str = "(\w+)"', PACKS).group(1)
    for remote, whole in re.findall(r'remote: "([^"]+)".*?sha256: "(\w+)"', PACKS, re.S):
        file = models / Path(remote).stem
        if file.exists():
            continue
        with urllib.request.urlopen(f"{WEIGHTS}{rev}/{remote}") as heard:
            packed = heard.read()
        plain = gzip.decompress(packed)
        if whole not in (hashlib.sha256(packed).hexdigest(), hashlib.sha256(plain).hexdigest()):
            sys.exit(f"FAILED: {remote} is not the pack that is named in the code")
        file.write_bytes(plain)


def runs(name, models):
    words = ["/usr/bin/time", "-l", KEPT / "voice", name, "--include-ignored", "--test-threads=1"]
    ran = subprocess.run(words, cwd=ROOT / "crates/ade-voice", env={"USTA_VOICE_MODELS": str(models)}, capture_output=True, text=True)
    if ran.returncode or "1 passed" not in ran.stdout:
        sys.exit(f"FAILED: {name}\n{ran.stdout}{ran.stderr}")
    peak = re.search(r"(\d+)\s+maximum resident set size", ran.stderr)
    own = re.search(r"(\d+)\s+peak memory footprint", ran.stderr)
    took = re.search(r"([\d.]+) real", ran.stderr)
    return [int(found.group(1)) / 1e6 for found in (peak, own)] + [float(took.group(1))]


def main():
    models = KEPT / "models"
    models.mkdir(parents=True, exist_ok=True)
    fetches(models)
    lines = ["| Recognition of recorded speech | Peak RSS | Peak footprint | Took |", "| - | - | - | - |"]
    for what, name in CASES.items():
        peak, own, took = runs(name, models)
        lines.append(f"| {what} | {peak:.0f} MB | {own:.0f} MB | {took:.1f} s |")
    (KEPT / "voice.md").write_text("\n".join(lines) + "\n")
    print("\n".join(lines))


main()
