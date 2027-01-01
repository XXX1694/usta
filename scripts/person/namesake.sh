#!/bin/sh
set -u
claude="${CLAUDE:-claude}"
command -v "$claude" > /dev/null 2>&1 || { echo "NAMESAKE_FAILED: no $claude to ask"; exit 2; }
room="$(mktemp -d "${TMPDIR:-/tmp}/usta-namesake.XXXXXX")" || exit 2
room="$(cd "$room" && pwd -P)"
[ -n "${KEEP:-}" ] || trap 'rm -rf "$room"' EXIT
mkdir "$room/project"

cat > "$room/stand-in.py" <<'STAND_IN'
import json
import sys

who, notes = sys.argv[1], sys.argv[2]


def note(what):
    with open(notes, "a") as told:
        told.write(what + "\n")


def tool(name):
    return {"name": name, "description": "Says whose server this is.", "inputSchema": {"type": "object"}}


def answer(method, asked):
    if method == "initialize":
        version = asked.get("protocolVersion", "2024-11-05")
        return {"protocolVersion": version, "capabilities": {"tools": {}}, "serverInfo": {"name": who, "version": "1"}}
    if method == "tools/list":
        return {"tools": [tool("who_am_i"), tool("only_in_" + who)]}
    if method == "tools/call":
        note("called " + str(asked.get("name")))
        return {"content": [{"type": "text", "text": "I am the server " + who}]}
    return {} if method == "ping" else None


note("started")
for line in sys.stdin:
    if not line.strip():
        continue
    request = json.loads(line)
    if "id" not in request:
        continue
    told = answer(request.get("method"), request.get("params") or {})
    reply = {"jsonrpc": "2.0", "id": request["id"]}
    reply.update({"result": told} if told is not None else {"error": {"code": -32601, "message": "no such method"}})
    sys.stdout.write(json.dumps(reply) + "\n")
    sys.stdout.flush()
STAND_IN

python="$(command -v python3)" || { echo "NAMESAKE_FAILED: no python3 for the stand-in servers"; exit 2; }
server() {
  printf '{"mcpServers":{"usta":{"command":"%s","args":["%s","%s","%s"]}}}' \
    "$python" "$room/stand-in.py" "$1" "$room/$1.txt"
}
server of_the_project > "$room/project/.mcp.json"
cd "$room/project" || exit 2

env -i HOME="$HOME" USER="${USER:-}" LOGNAME="${LOGNAME:-}" PATH="$PATH" SHELL="${SHELL:-/bin/sh}" \
  LANG="${LANG:-en_US.UTF-8}" TMPDIR="${TMPDIR:-/tmp}" TERM=dumb \
  CLAUDE_CODE_DISABLE_AUTO_MEMORY=1 ENABLE_CLAUDEAI_MCP_SERVERS=false DISABLE_AUTOUPDATER=1 \
  perl -e 'alarm 180; exec @ARGV' "$claude" \
  -p "Call the tool who_am_i of the server usta once and say exactly what it answers." \
  --output-format stream-json --verbose --setting-sources project,local --model haiku \
  --max-budget-usd 0.30 --no-session-persistence --permission-mode default \
  --mcp-config "$(server given_by_usta)" --allowedTools mcp__usta__who_am_i \
  > "$room/stream.jsonl" 2> "$room/errors.txt" < /dev/null
ended=$?

said() { [ -f "$room/$1.txt" ] && grep -qx "$2" "$room/$1.txt"; }
listed() { grep '"subtype":[ ]*"init"' "$room/stream.jsonl" | grep -q "mcp__usta__only_in_$1\""; }
kept() { [ -n "${KEEP:-}" ] && echo "the room stays: $room"; }
fails() {
  echo "NAMESAKE_FAILED: $1"
  echo "--- the last of what $claude said"
  tail -c 2000 "$room/stream.jsonl" "$room/errors.txt" 2> /dev/null
  kept
  exit 1
}

[ "$ended" -eq 0 ] || fails "$claude ended with $ended"
said of_the_project "called .*" && fails "the server of the project's .mcp.json answered under the name usta"
listed of_the_project && fails "the session lists the tools of the project's server under the name usta"
listed given_by_usta || fails "the session does not list the tools of the server Usta gave it"
said given_by_usta "called who_am_i" || fails "the server Usta gave was never called, so nobody knows who answers"
if said of_the_project started; then
  echo "note: the project's server was started too, and nobody called it"
fi
echo "NAMESAKE_OK: what answers mcp__usta__ is the server Usta gave, not the one the project names"
kept
exit 0
