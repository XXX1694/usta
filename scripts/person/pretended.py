import http.server
import json
import os
import subprocess
import sys
import threading
from pathlib import Path

LOGIN = "harbourmaster-ada"
SERVER = "harbour-tide"
HOST = "pier-nine"
MISTAKE = "the tide is out at pier nine"
SERVICES = {"tide-gauge": 5439, "lantern": 8097}
VERSION_OF_CLAUDE = "2.9.41"
PORT, COLOUR = 5193, "#c81e96"
BESIDE = Path(__file__).resolve().parent

CLAUDE = r"""
case "$1 $2" in
  "--version "*) echo "{version} (Claude Code)" ;;
  "auth status") cat "{account}" ;;
  "mcp list") echo "{server}: https://tide.harbour.example/mcp (HTTP) - ✓ Connected" ;;
  *) exec "{python}" "{beside}/agent.py" {port} "{asked}" "$@" ;;
esac
"""

GH = r"""
case "$*" in
  "api user --jq .login") echo "{login}" ;;
  *) echo "the pretended gh does not know: $*" >&2; exit 1 ;;
esac
"""

DOCKER = r"""
case "$*" in
  "ps -a "*) cat "{containers}" ;;
  "compose config --services"|"compose --profile "*) printf '{services}' ;;
  "context show") echo default ;;
  "events "*) sleep 900 ;;
  *) echo "the pretended docker does not know: $*" >&2; exit 1 ;;
esac
"""

SSH = """
echo "The pier answers"
sleep 900
"""

NPM = r"""
case "$*" in
  "run dev"*) exec "{python}" "{beside}/serves.py" {port} "{colour}" "{asked}" ;;
  *) echo "the pretended npm does not know: $*" >&2; exit 1 ;;
esac
"""

PYRIGHT = """
exec "{python}" "{beside}/speaks.py" "{mistake}"
"""

ACCOUNTS = {
    "out": {"loggedIn": False, "authMethod": "none"},
    "expired": {"loggedIn": True, "authMethod": "claude.ai", "loginExpiresAt": "2020-01-01T00:00:00Z"},
    "in": {"loggedIn": True, "authMethod": "claude.ai", "subscriptionType": "harbour"},
}


class World:
    def __init__(self, home, project):
        self.home, self.project = home, project
        self.programs = home / ".local" / "bin"
        self.asked = home / "asked.txt"
        self.account = home / "account.json"
        self.containers = home / "containers.jsonl"

    def puts(self, name, script):
        program = self.programs / name
        program.write_text(f'#!/bin/sh\necho "{name} $1 $2 $3" >> "{self.asked}"\n{script.strip()}\n')
        program.chmod(0o755)

    def claude_is(self, state):
        fresh = self.account.with_suffix(".new")
        fresh.write_text(json.dumps(ACCOUNTS[state]))
        os.replace(fresh, self.account)

    def stands(self):
        self.programs.mkdir(parents=True)
        self.project.mkdir(parents=True)
        self.claude_is("out")
        python = {"python": sys.executable, "beside": BESIDE, "port": PORT, "colour": COLOUR}
        python |= {"mistake": MISTAKE, "asked": self.asked}
        told = {"version": VERSION_OF_CLAUDE, "account": self.account, "server": SERVER}
        self.puts("claude", filled(CLAUDE, {**told, **python}))
        self.puts("gh", filled(GH, {"login": LOGIN}))
        names = "".join(f"{name}\\n" for name in SERVICES)
        self.puts("docker", filled(DOCKER, {"containers": self.containers, "services": names}))
        self.puts("ssh", SSH)
        self.puts("npm", filled(NPM, python))
        self.puts("pyright-langserver", filled(PYRIGHT, python))
        for name in (".zprofile", ".zshrc"):
            (self.home / name).write_text(f'export PATH="{self.programs}:$PATH"\n')
        config = f"Host {HOST}\n  HostName {HOST}.harbour.example\n  User ada\n  Port 2229\n"
        (self.home / ".ssh").mkdir(mode=0o700)
        (self.home / ".ssh" / "config").write_text(config)
        self.containers.write_text("".join(self.container(*each) for each in SERVICES.items()))
        self.builds_the_project()

    def container(self, name, port):
        told = {
            "id": f"{port}1f",
            "name": f"harbour-{name}-1",
            "state": "running",
            "status": "Up 7 minutes (healthy)",
            "ports": f"0.0.0.0:{port}->{port}/tcp",
            "project": "harbour",
            "service": name,
            "dir": str(self.project),
            "print": "8965",
            "once": "False",
        }
        return json.dumps(told) + "\n"

    def builds_the_project(self):
        services = "".join(f"  {name}:\n    image: {name}\n" for name in SERVICES)
        (self.project / "compose.yaml").write_text(f"services:\n{services}")
        (self.project / "tide.py").write_text("tide = 9\n")
        (self.project / "pyproject.toml").write_text('[project]\nname = "harbour"\n')
        web = {"scripts": {"dev": "vite"}, "devDependencies": {"vite": "7.0.0"}}
        (self.project / "package.json").write_text(json.dumps(web))
        as_ada = ["-c", "user.name=Ada", "-c", "user.email=ada@harbour.example"]
        for words in (["init", "-q"], ["add", "."], [*as_ada, "commit", "-q", "-m", "The pier"]):
            told = {"HOME": str(self.home), "PATH": "/usr/bin:/bin"}
            subprocess.run(["git", *words], cwd=self.project, env=told, check=True)


def filled(script, told):
    for name, value in told.items():
        script = script.replace("{" + name + "}", str(value))
    return script


class Page:
    def __init__(self, version, build):
        latest = {"tag_name": f"v{version}-beta.{build}", "body": "* The pier is longer", "assets": []}
        digest = "sha256:" + "0" * 64
        latest["assets"].append({"name": "Usta.dmg", "size": 1024, "digest": digest})
        said = json.dumps(latest).encode()

        class Answers(http.server.BaseHTTPRequestHandler):
            def log_message(self, *_):
                pass

            def do_GET(self):
                if self.path != "/latest":
                    return self.send_error(404)
                self.send_response(200)
                self.send_header("Content-Length", str(len(said)))
                self.end_headers()
                self.wfile.write(said)

        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Answers)
        self.home = f"http://127.0.0.1:{self.server.server_address[1]}/"
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
