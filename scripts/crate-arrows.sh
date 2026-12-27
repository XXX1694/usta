#!/bin/sh
set -u
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root" || exit 1
python3 - "$root" <<'PY'
import sys
import tomllib
from pathlib import Path

root = Path(sys.argv[1])
edges: list[tuple[str, str]] = []
errors: list[str] = []

for toml in sorted((root / "crates").glob("*/Cargo.toml")):
    data = tomllib.loads(toml.read_text())
    name = data["package"]["name"]
    deps: set[str] = set()
    sections = [data.get("dependencies", {}), data.get("dev-dependencies", {}), data.get("build-dependencies", {})]
    for target in data.get("target", {}).values():
        sections.append(target.get("dependencies", {}))
        sections.append(target.get("dev-dependencies", {}))
    for section in sections:
        for dep in section:
            if dep.startswith("ade-") or dep.startswith("gpui"):
                deps.add(dep)
    for dep in sorted(deps):
        edges.append((name, dep))

for crate, dep in edges:
    if dep.startswith("gpui") and crate != "ade-ui":
        errors.append(f"{crate} must not depend on {dep}; only ade-ui may use gpui-kit")
    if dep in ("gpui", "gpui-component"):
        errors.append(f"{crate} depends on {dep}; use the gpui-kit facade only")
    if dep == "ade-ui":
        errors.append(f"{crate} must not depend on ade-ui")

core_deps = {dep for crate, dep in edges if crate == "ade-core" and dep.startswith("ade-")}
if core_deps - {"ade-words"}:
    errors.append(f"ade-core may only depend on ade-words among ade-* crates; found {sorted(core_deps)}")

graph: dict[str, list[str]] = {}
for crate, dep in edges:
    if dep.startswith("ade-"):
        graph.setdefault(crate, []).append(dep)

seen: set[str] = set()
stack: list[str] = []

def dfs(node: str) -> None:
    if node in stack:
        cycle = stack[stack.index(node) :] + [node]
        errors.append("ade-* dependency cycle: " + " -> ".join(cycle))
        return
    if node in seen:
        return
    seen.add(node)
    stack.append(node)
    for nxt in graph.get(node, []):
        dfs(nxt)
    stack.pop()

for crate in list(graph):
    dfs(crate)

if errors:
    print("crate dependency boundaries broken:", file=sys.stderr)
    for err in errors:
        print(f"  {err}", file=sys.stderr)
    sys.exit(1)
PY
