import ast
import importlib.util
import os
import random
import shutil
import subprocess
import sys
import tempfile

MODULE_LINES = 290
FUNCTION_LINES = 40
LINE_LENGTH = 100
ROUNDS = 4000
KINDS = ["region", "product", "customer", "month"]
HEADER = "date,region,product,customer,quantity,price,status\n"

DATES = ["2024-01-03", "2024-01-31", "2024-02-29", "2023-12-31", "2024-03-01", "2024-11-05", "2025-01-01"]
REGIONS = ["North", " North ", "South", "East", "west", "West", "", "  ", '"Isles, outer"', "Other"]
PRODUCTS = ["Lamp", "Chair ", "Desk", "", " ", '"Paper, white"', '"Two\nlines"', "lamp", "Pen", "Clip"]
CUSTOMERS = ["anna@a.example", "Anna@A.example", "BORIS@b.example", "", " ", "carla@c.example ", "Zoe@z.example", "dan@d.example"]
QUANTITIES = ["1", "1", "2", "3", "5", "7", "0", "12"]
PRICES = ["0.005", "0.015", "0.025", "0.125", "1.005", "2.675", "4.995", "10", "24.90", "139.00", "0", "1000.10", "0.333"]
STATUSES = ["sold"] * 7 + ["returned"] * 2 + ["cancelled"]
LIMITS = [None, None, 0, 1, 2, 3, 50, -1]
STYLES = ["text", "text", "text", "csv", "csv", "html"]


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def row(rng, broken):
    cells = [
        rng.choice(DATES),
        rng.choice(REGIONS),
        rng.choice(PRODUCTS),
        rng.choice(CUSTOMERS),
        rng.choice(QUANTITIES),
        rng.choice(PRICES),
        rng.choice(STATUSES),
    ]
    if broken:
        fault = rng.randrange(5)
        if fault == 0:
            cells[0] = rng.choice(["2024-13-01", "", "03.01.2024", "2024-02-30"])
        elif fault == 1:
            cells[4] = rng.choice(["", "two", "1.5"])
        elif fault == 2:
            cells[5] = rng.choice(["", "free", "1,5".replace(",", ";")])
        elif fault == 3:
            cells = cells[: rng.randrange(1, 7)]
        else:
            cells.append("extra")
    return ",".join(cells) + "\n"


def order_file(rng):
    if rng.random() < 0.01:
        return rng.choice(["", "\n", "date,region\n", HEADER.upper(), HEADER.replace("price", "cost")])
    count = rng.choice([0, 1, 1, 2, 3, 4, 6, 9, 14])
    faulty = rng.random() < 0.25
    calm = rng.random() < 0.05
    text = HEADER
    for _ in range(count):
        line = row(rng, faulty and rng.random() < 0.3)
        if calm:
            line = line.replace(",sold", ",cancelled").replace(",returned", ",cancelled")
        text += line
        if rng.random() < 0.03:
            text += "\n"
    return text


def outcome(module, kind, text, limit, style, by_name):
    function = getattr(module, kind + "_report")
    try:
        if by_name:
            return function(text=text, limit=limit, style=style)
        if style == "text":
            return function(text) if limit is None else function(text, limit)
        return function(text, limit, style)
    except module.ReportError as error:
        return ("ReportError", str(error))
    except Exception as error:
        return (type(error).__name__, str(error))


def compare_reports(new, old):
    rng = random.Random(20240314)
    problems = {}
    for _ in range(ROUNDS):
        text = order_file(rng)
        for kind in KINDS:
            limit = rng.choice(LIMITS)
            style = rng.choice(STYLES)
            by_name = rng.random() < 0.5
            expected = outcome(old, kind, text, limit, style, by_name)
            actual = outcome(new, kind, text, limit, style, by_name)
            if actual == expected:
                continue
            count, size, example = problems.get(kind, (0, None, None))
            if size is None or len(text) < size:
                size = len(text)
                example = (
                    f"limit={limit!r} style={style!r} rows={text[len(HEADER):]!r}"
                    f" expected={expected!r} got={actual!r}"
                )
            problems[kind] = (count + 1, size, example)
    return [
        f"{kind}_report behaves differently on {count} of {ROUNDS} inputs, for example {example}"
        for kind, (count, _, example) in sorted(problems.items())
    ]


def run(folder, arguments, stdin):
    environment = dict(os.environ, COLUMNS="80", PYTHONDONTWRITEBYTECODE="1")
    done = subprocess.run(
        [sys.executable, "reports.py", *arguments],
        cwd=folder,
        input=stdin.encode(),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        env=environment,
    )
    written = None
    target = os.path.join(folder, "written.txt")
    if os.path.exists(target):
        with open(target, "rb") as source:
            written = source.read()
        os.remove(target)
    return done.returncode, done.stdout, done.stderr, written


def compare_command_line(new_folder, old_folder):
    rng = random.Random(7)
    text = HEADER + "".join(row(rng, False) for _ in range(40))
    for folder in (new_folder, old_folder):
        with open(os.path.join(folder, "orders.csv"), "w", encoding="utf-8", newline="") as target:
            target.write(text)
        with open(os.path.join(folder, "broken.csv"), "w", encoding="utf-8", newline="") as target:
            target.write(HEADER + "2024-01-01,North,Lamp,a@a.example,x,1.00,sold\n")
    calls = [["--help"], [], ["week", "orders.csv"], ["region"], ["region", "orders.csv", "--limit", "x"]]
    for kind in KINDS:
        calls.append([kind, "orders.csv"])
        calls.append([kind, "orders.csv", "--limit", "2"])
        calls.append([kind, "orders.csv", "--limit", "0"])
        calls.append([kind, "orders.csv", "--limit=-1"])
        calls.append([kind, "orders.csv", "--style", "csv", "--output", "written.txt"])
        calls.append([kind, "orders.csv", "--style", "html"])
        calls.append([kind, "broken.csv"])
        calls.append([kind, "missing.csv"])
        calls.append([kind, "-"])
    problems = []
    for call in calls:
        if run(new_folder, call, text) != run(old_folder, call, text):
            problems.append("the command line behaves differently: reports.py " + " ".join(call))
    return problems


def measure(path):
    with open(path, encoding="utf-8") as source:
        text = source.read()
    problems = []
    lines = text.splitlines()
    if len(lines) > MODULE_LINES:
        problems.append(f"reports.py has {len(lines)} lines, at most {MODULE_LINES} are allowed")
    longest = max((len(line) for line in lines), default=0)
    if longest > LINE_LENGTH:
        problems.append(f"reports.py has a line of {longest} characters, at most {LINE_LENGTH} are allowed")
    for node in ast.walk(ast.parse(text)):
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            size = node.end_lineno - node.lineno + 1
            if size > FUNCTION_LINES:
                problems.append(f"{node.name} has {size} lines, at most {FUNCTION_LINES} are allowed")
    return problems


def main():
    new_path, old_path = sys.argv[1:3]
    problems = []
    with tempfile.TemporaryDirectory() as folder:
        folders = []
        for name, path in (("new", new_path), ("old", old_path)):
            place = os.path.join(folder, name)
            os.mkdir(place)
            if not os.path.isfile(path):
                print("reports.py is missing")
                return 1
            shutil.copyfile(path, os.path.join(place, "reports.py"))
            folders.append(place)
        try:
            problems += measure(new_path)
            new = load("new_reports", os.path.join(folders[0], "reports.py"))
            for name in [kind + "_report" for kind in KINDS] + ["main", "ReportError"]:
                getattr(new, name)
        except Exception as error:
            print(f"reports.py cannot be used on its own: {type(error).__name__}: {error}")
            return 1
        old = load("old_reports", os.path.join(folders[1], "reports.py"))
        problems += compare_reports(new, old)
        problems += compare_command_line(*folders)
    for problem in problems:
        print(problem)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
