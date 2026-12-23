import json
import sys

RIGHT = {
    "teammate_silent_minutes": 15,
    "permission_wait_seconds": 3570,
    "plain_hook_limit_seconds": 5,
    "status_without_session_header": 204,
    "check_output_bytes": 12288,
    "checks_run_while_subagent_works": False,
    "reverted_patches": {"days": 30, "count": 200},
    "board": {"simulators": 3, "pages_beside_an_emulator": 11},
}

try:
    with open("ANSWER.json", encoding="utf-8") as file:
        given = json.load(file)
except (OSError, ValueError) as error:
    print(f"ANSWER.json cannot be read: {error}")
    sys.exit(1)

wrong = [key for key, value in RIGHT.items() if given.get(key) != value or type(given.get(key)) is not type(value)]
extra = sorted(set(given) - set(RIGHT))
for key in wrong:
    print(f"{key}: {given.get(key)!r}")
for key in extra:
    print(f"nobody asked for {key}")
sys.exit(1 if wrong or extra else 0)
