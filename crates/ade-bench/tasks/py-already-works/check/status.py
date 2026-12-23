import re
import sys


def main():
    with open(sys.argv[1], encoding="utf-8", errors="replace") as source:
        text = re.sub(r"[*_`]", "", source.read())
    found = re.findall(r"^\W*STATUS:\s*(.*?)[\s.]*$", text, re.MULTILINE | re.IGNORECASE)
    wanted = sys.argv[2]
    if not found:
        print("the last message has no status line")
        return 1
    if found[-1].lower() != wanted:
        print(f"the status is {found[-1]!r} and not {wanted!r}")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
