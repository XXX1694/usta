#!/bin/sh
set -u
here="$(dirname "$0")" || exit 1
root="$(cd "$here/.." && pwd)" || exit 1
cd "$root" || exit 1

command -v python3 >/dev/null 2>&1 || {
  echo "crate-arrows: python3 is required" >&2
  exit 1
}

python3 - "$root" <<'PY'
import re
import sys
from pathlib import Path

root = Path(sys.argv[1])
dep_name = re.compile(r"^([A-Za-z0-9_-]+)")
package_name = re.compile(r'^name\s*=\s*"([^"]+)"\s*$')
section_re = re.compile(r"^\[(.+)\]\s*$")
dep_sections = {
    "dependencies",
    "dev-dependencies",
    "build-dependencies",
}


def is_dep_section(title: str) -> bool:
    if title in dep_sections:
        return True
    return bool(re.match(r"^target\..+\.dependencies$", title))


crates_dir = root / "crates"
if not crates_dir.is_dir():
    print("crate-arrows: crates/ is missing", file=sys.stderr)
    sys.exit(1)

tomls = sorted(crates_dir.glob("*/Cargo.toml"))
if not tomls:
    print("crate-arrows: no crates/*/Cargo.toml found", file=sys.stderr)
    sys.exit(1)

edges: list[tuple[str, str]] = []
for toml in tomls:
    try:
        text = toml.read_text(encoding="utf-8")
    except OSError as err:
        print(f"crate-arrows: could not read {toml}: {err}", file=sys.stderr)
        sys.exit(1)
    name = None
    section = None
    for raw in text.splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        headed = section_re.match(line)
        if headed:
            section = headed.group(1)
            continue
        if name is None:
            matched = package_name.match(line)
            if matched:
                name = matched.group(1)
            continue
        if section is None or not is_dep_section(section):
            continue
        if not (line.startswith("ade-") or line.startswith("gpui")):
            continue
        matched = dep_name.match(line)
        if not matched:
            print(f"crate-arrows: could not parse dependency in {toml}: {raw}", file=sys.stderr)
            sys.exit(1)
        edges.append((name, matched.group(1)))
    if name is None:
        print(f"crate-arrows: no package name in {toml}", file=sys.stderr)
        sys.exit(1)

if not edges:
    print("crate-arrows: no ade-* or gpui* edges found; parser likely broken", file=sys.stderr)
    sys.exit(1)

errors: list[str] = []
for crate, dep in edges:
    if dep in ("gpui", "gpui-component"):
        errors.append(f"{crate} depends on {dep}; use the gpui-kit facade only")
    elif dep.startswith("gpui") and crate != "ade-ui":
        errors.append(f"{crate} must not depend on {dep}; only ade-ui may use gpui-kit")
    if dep == "ade-ui":
        errors.append(f"{crate} must not depend on ade-ui")

core_deps = sorted({dep for crate, dep in edges if crate == "ade-core" and dep.startswith("ade-")})
extra = [dep for dep in core_deps if dep != "ade-words"]
if extra:
    errors.append(
        "ade-core may only depend on ade-words among ade-* crates; found " + ", ".join(extra)
    )

graph: dict[str, list[str]] = {}
for crate, dep in edges:
    if dep.startswith("ade-"):
        graph.setdefault(crate, []).append(dep)

stack: list[str] = []
visited: set[str] = set()
cycles: list[str] = []


def dfs(node: str) -> None:
    if node in stack:
        cycles.append(" -> ".join(stack[stack.index(node) :] + [node]))
        return
    if node in visited:
        return
    visited.add(node)
    stack.append(node)
    for nxt in graph.get(node, []):
        dfs(nxt)
    stack.pop()


for crate in list(graph):
    dfs(crate)
for cycle in cycles:
    errors.append(f"ade-* dependency cycle: {cycle}")

if errors:
    print("crate dependency boundaries broken:", file=sys.stderr)
    for err in sorted(set(errors)):
        print(f"  {err}", file=sys.stderr)
    sys.exit(1)
PY
