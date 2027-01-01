import json
import os
import socket
import subprocess
import sys
import time
from pathlib import Path

sys.dont_write_bytecode = True

import night_agent

PORT = int(sys.argv[1])
NOTES = sys.argv[2]
SAID = sys.argv[3:]


def notes(words):
    with open(NOTES, "a") as told:
        print(f"{time.strftime('%H:%M:%S')} {words}", file=told)


def is_served():
    with socket.socket() as wire:
        wire.settimeout(1)
        return wire.connect_ex(("127.0.0.1", PORT)) == 0


def says(server, told):
    server.stdin.write(json.dumps({"jsonrpc": "2.0", **told}).encode() + b"\n")
    server.stdin.flush()


def hears(server, number):
    for line in server.stdout:
        told = json.loads(line)
        if told.get("id") == number:
            return told
    return None


def opens_the_page():
    tools = json.loads(SAID[SAID.index("--mcp-config") + 1])["mcpServers"]["usta"]
    words = [tools["command"], *tools["args"]]
    server = subprocess.Popen(words, stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    who = {"name": "pretended", "version": "1"}
    begins = {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": who}
    says(server, {"id": 1, "method": "initialize", "params": begins})
    hears(server, 1)
    says(server, {"method": "notifications/initialized"})
    call = {"name": "open_app", "arguments": {"target": f"http://localhost:{PORT}/"}}
    notes("asks for the page")
    says(server, {"id": 2, "method": "tools/call", "params": call})
    notes(f"opened {json.dumps(hears(server, 2))}")


if Path.cwd().resolve() != Path(NOTES).parent / "Work" / "harbour":
    night_agent.works(os.environ["USTA_SESSION"], Path.cwd(), SAID, Path(NOTES).with_name("tide-is-in"))
    sys.exit()
print("The pier is open", flush=True)
while not is_served():
    time.sleep(0.5)
opens_the_page()
while True:
    time.sleep(60)
