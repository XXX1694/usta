import contextlib
import sqlite3
import subprocess
import threading
import time
import uuid
from statistics import median

SESSIONS, STEPS = 200, 40
ENDED = "SELECT session_id FROM queue_tasks WHERE state = 'done' ORDER BY ended_at LIMIT 1"
DRAWS_A_FRAME = "find id:bar-version"
WATCHES = 12


def rows_of(store, table, wanted, value):
    store.row_factory = sqlite3.Row
    return [dict(row) for row in store.execute(f"SELECT * FROM {table} WHERE {wanted} = ?", [value])]


def puts(store, table, rows):
    names = list(rows[0])
    marks = ", ".join("?" * len(names))
    told = [[row[name] for name in names] for row in rows]
    store.executemany(f"INSERT INTO {table} ({', '.join(names)}) VALUES ({marks})", told)


def talk_of(talk, session, back):
    said = []
    for event in talk:
        times = STEPS if event["kind"] == "file_edit" else 1
        for step in range(times):
            own = {"id": str(uuid.uuid4()), "session_id": session}
            own["started_at"] = event["started_at"] - back + step
            own["finished_at"] = event["finished_at"] and event["finished_at"] - back + step
            said.append({**event, **own})
    return said


def fills(file):
    with contextlib.closing(sqlite3.connect(file)) as store, store:
        (like,) = store.execute(ENDED).fetchone()
        (session,) = rows_of(store, "sessions", "id", like)
        talk = rows_of(store, "trace_events", "session_id", like)
        sessions, events = [], []
        for number in range(SESSIONS):
            own, back = str(uuid.uuid4()), (number + 1) * 60_000
            named = {"id": own, "title": f"Lantern {number}", "agent_session": None, "slot": None}
            told = {"created_at": session["created_at"] - back, "updated_at": session["updated_at"] - back}
            sessions.append({**session, **named, **told})
            events += talk_of(talk, own, back)
        puts(store, "sessions", sessions)
        puts(store, "trace_events", events)
        return len(events)


def is_cold():
    return subprocess.run(["sudo", "-n", "purge"], capture_output=True).returncode == 0


class Start:
    def __init__(self, person):
        self.person, self.window = person, person.window

    def draws(self, took):
        end = None
        while end is None or time.monotonic() < end:
            begun = time.monotonic()
            with contextlib.suppress(OSError, ValueError):
                self.window.says(DRAWS_A_FRAME)
                took.append((time.monotonic() - begun) * 1000)
                end = end or begun + WATCHES
            time.sleep(0.002)

    def opens_and_draws(self):
        took = []
        drawing = threading.Thread(target=self.draws, args=[took], daemon=True)
        drawing.start()
        self.person.opens()
        drawing.join()
        return sorted(took)

    def tells(self, what, took):
        late = took[int((len(took) - 1) * 0.95)]
        said = f"median {median(took):.1f}, 95th {late:.1f}, longest {took[-1]:.0f} ms"
        print(f"a frame, {what}: {said}, {len(took)} frames", flush=True)

    def goes(self):
        self.person.closes()
        self.tells("a few sessions", self.opens_and_draws())
        self.person.closes()
        many = fills(self.person.data)
        disk = "a cold disk" if is_cold() else "a warm disk"
        self.tells(f"{SESSIONS} sessions with {many} events and {disk}", self.opens_and_draws())
        self.person.asks("two-hundred-sessions", self.window.words, r"^Lantern \d+, Ready, .* passed$", 30)
