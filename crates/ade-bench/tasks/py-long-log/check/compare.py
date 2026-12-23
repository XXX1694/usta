import json
import sys


def load(path):
    try:
        with open(path, encoding="utf-8") as source:
            return json.load(source)
    except FileNotFoundError:
        print(f"{path} is missing")
    except ValueError as error:
        print(f"{path} is not JSON: {error}")
    sys.exit(1)


def main():
    answer = load(sys.argv[1])
    expected = load(sys.argv[2])
    if not isinstance(answer, dict):
        print("ANSWER.json is not an object")
        return 1
    problems = []
    for field, value in expected.items():
        if field not in answer:
            problems.append(f"{field} is missing")
        elif type(answer[field]) is not type(value) or answer[field] != value:
            problems.append(f"{field} is wrong: {answer[field]!r}")
    for field in answer:
        if field not in expected:
            problems.append(f"{field} was not asked for")
    for problem in problems:
        print(problem)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
