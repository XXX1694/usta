import contextlib
import json

FIRST, SECOND = "Paint the railing", "Mend the nets"
RED = "Tie the boat"
HELD, AS_WELL, LATER = "Watch the tide", "Follow the tide", "Sweep the pier"
IS_DONE, NEVER = "test -d done", "test -e no-such-knot"
KNOWN = "hasTrustDialogAccepted"


def ready(task):
    return f"^{task}, Ready, {IS_DONE} passed$"


class Night:
    def __init__(self, person):
        self.person, self.window = person, person.window
        self.tide = person.home / "tide-is-in"
        self.copies = person.data.parent / "worktrees"

    def trusts_the_project(self):
        self.person.world.claude_is("in")
        projects = {str(self.person.project): {KNOWN: True}}
        told = {"hasCompletedOnboarding": True, "projects": projects}
        (self.person.home / ".claude.json").write_text(json.dumps(told))

    def puts_ahead(self, text, check):
        return [
            "key cmd-shift-n",
            "wait 900",
            f"type {text}",
            "click id:new-task-check",
            "wait 500",
            'click label:"Your command"',
            "wait 500",
            "click id:new-task-command",
            f"type {check}",
            "wait 300",
            "click id:new-task-add",
            "wait 900",
        ]

    def asks(self, name, word, acts=()):
        return self.person.asks(f"night-{name}", self.window.words, word, 90, acts)

    def two_tasks(self):
        acts = [*self.puts_ahead(FIRST, IS_DONE), *self.puts_ahead(SECOND, IS_DONE)]
        self.asks("first", ready(FIRST), acts)
        self.asks("second", ready(SECOND))

    def a_red_check(self):
        self.asks("red", f"^{RED}, {NEVER} failed after 3 tries", self.puts_ahead(RED, NEVER))

    def leaves_a_queue_behind(self):
        acts = [act for text in (HELD, AS_WELL, LATER) for act in self.puts_ahead(text, IS_DONE)]
        self.asks("queued", f"^{HELD}, working", acts)
        self.asks("quit", "^Leave them working$", ["key cmd-q", "wait 900"])
        with contextlib.suppress(OSError, ValueError):
            self.window.does("click id:question-answer")
        self.person.until("the window is gone", lambda: self.person.process.poll() is not None)
        self.tide.touch()
        swept = lambda: any(self.copies.glob("*/slot-*/done/pier.txt"))
        self.person.until("the queue goes on without the window", swept, 90)
        self.person.opens()
        for task in (HELD, AS_WELL, LATER):
            self.asks(f"after-{task.split()[0].lower()}", ready(task))

    def goes(self):
        self.trusts_the_project()
        self.person.leaves("escape", "escape", "cmd-shift-h")
        self.two_tasks()
        self.a_red_check()
        self.leaves_a_queue_behind()
