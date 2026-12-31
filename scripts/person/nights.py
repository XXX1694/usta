import json
import re
import subprocess
import sys
import time

BEGINS, ENDS = "\x1b[200~", "\x1b[201~"


class Hooks:
    def __init__(self, said, about):
        given = said[said.index("--settings") + 1] if "--settings" in said else "{}"
        self.told, self.about = json.loads(given).get("hooks") or {}, about

    def tells(self, event, **facts):
        told = {"hook_event_name": event, "permission_mode": "default", **self.about, **facts}
        tool, blocks = facts.get("tool_name", ""), False
        for group in self.told.get(event, []):
            wanted = group.get("matcher") or "*"
            if tool and wanted != "*" and not re.search(f"^(?:{wanted})$", tool):
                continue
            for hook in group["hooks"]:
                words = {"input": json.dumps(told), "text": True, "capture_output": True}
                heard = subprocess.run(hook["command"], shell=True, **words).stdout
                blocks |= re.search(r'"decision":\s*"block"', heard) is not None
        return blocks


def hears():
    text = ""
    for line in sys.stdin:
        text += line
        if BEGINS not in text or ENDS in text:
            return text.replace(BEGINS, "").replace(ENDS, "").strip()
    return None


def writes(hooks, file, text):
    call = {"tool_name": "Write", "tool_use_id": f"w{time.time_ns()}"}
    call["tool_input"] = {"file_path": str(file), "content": text}
    hooks.tells("PreToolUse", **call)
    file.parent.mkdir(exist_ok=True)
    with open(file, "a") as told:
        told.write(f"{text}\n")
    hooks.tells("PostToolUse", **call, tool_response={"filePath": str(file)})


def works(session, folder, said, tide):
    hooks = Hooks(said, {"session_id": f"c0de-{session}", "cwd": str(folder)})
    sys.stdout.write("\x1b[?2004h")
    hooks.tells("SessionStart", source="startup")
    print("The pier is open", flush=True)
    while (text := hears()) is not None:
        hooks.tells("UserPromptSubmit", prompt=text)
        while "tide" in text and not tide.exists():
            time.sleep(0.1)
        done = folder / "done" / f"{text.split()[-1]}.txt"
        writes(hooks, done, text)
        while hooks.tells("Stop", last_assistant_message=f"It is done: {text}"):
            writes(hooks, done, text)
