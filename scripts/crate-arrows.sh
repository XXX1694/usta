#!/bin/sh
set -u
here="$(dirname "$0")" || exit 1
root="$(cd "$here/.." && pwd)" || exit 1
cd "$root" || exit 1

command -v cargo >/dev/null 2>&1 || {
  echo "crate-arrows: cargo is required" >&2
  exit 1
}
command -v python3 >/dev/null 2>&1 || {
  echo "crate-arrows: python3 is required" >&2
  exit 1
}

meta="$(mktemp)" || exit 1
err="$(mktemp)" || {
  rm -f "$meta"
  exit 1
}
trap 'rm -f "$meta" "$err"' EXIT

set +e
cargo metadata --no-deps --offline --format-version 1 --manifest-path "$root/Cargo.toml" > "$meta" 2>"$err"
code=$?
set -e
if [ "$code" -ne 0 ]; then
  echo "crate-arrows: cargo metadata failed:" >&2
  cat "$err" >&2
  exit 1
fi
if [ ! -s "$meta" ]; then
  echo "crate-arrows: cargo metadata produced no output" >&2
  exit 1
fi

python3 - "$root" "$meta" <<'PY'
import json
import sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
meta_path = Path(sys.argv[2])
crates_root = (root / "crates").resolve()

try:
    data = json.loads(meta_path.read_text(encoding="utf-8"))
except (OSError, json.JSONDecodeError) as err:
    print(f"crate-arrows: could not read cargo metadata JSON: {err}", file=sys.stderr)
    sys.exit(1)

packages = data.get("packages")
if not isinstance(packages, list) or not packages:
    print("crate-arrows: cargo metadata has no packages", file=sys.stderr)
    sys.exit(1)

edges: list[tuple[str, str]] = []
for package in packages:
    name = package.get("name")
    manifest = package.get("manifest_path")
    deps = package.get("dependencies")
    if not isinstance(name, str) or not isinstance(manifest, str) or not isinstance(deps, list):
        print("crate-arrows: unexpected package shape in cargo metadata", file=sys.stderr)
        sys.exit(1)
    try:
        manifest_path = Path(manifest).resolve()
        manifest_path.relative_to(crates_root)
    except ValueError:
        continue
    for dep in deps:
        if not isinstance(dep, dict) or not isinstance(dep.get("name"), str):
            print(f"crate-arrows: unexpected dependency shape in {name}", file=sys.stderr)
            sys.exit(1)
        dep_name = dep["name"]
        if dep_name.startswith("ade-") or dep_name.startswith("gpui"):
            edges.append((name, dep_name))

if not edges:
    print("crate-arrows: no ade-* or gpui* edges found; metadata likely incomplete", file=sys.stderr)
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
