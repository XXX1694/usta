import json
import sys

WORDS = sys.argv[1]


def hears(wire):
    length = 0
    for line in iter(wire.readline, b""):
        told = line.strip().decode()
        if told.startswith("Content-Length: "):
            length = int(told.removeprefix("Content-Length: "))
        elif not told and length:
            return json.loads(wire.read(length))
    return None


def says(told):
    body = json.dumps({"jsonrpc": "2.0", **told}).encode()
    sys.stdout.buffer.write(b"Content-Length: %d\r\n\r\n%s" % (len(body), body))
    sys.stdout.buffer.flush()


def finds(document):
    place = {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 4}}
    mistake = {"range": place, "severity": 1, "message": WORDS, "source": "tide"}
    told = {"uri": document["uri"], "diagnostics": [mistake]}
    says({"method": "textDocument/publishDiagnostics", "params": told})


while message := hears(sys.stdin.buffer):
    method, number = message.get("method"), message.get("id")
    if method == "initialize":
        able = {"textDocumentSync": 1, "hoverProvider": True}
        says({"id": number, "result": {"capabilities": able}})
    elif method in ("textDocument/didOpen", "textDocument/didChange"):
        finds(message["params"]["textDocument"])
    elif method == "exit":
        break
    elif method and number is not None:
        says({"id": number, "result": None})
