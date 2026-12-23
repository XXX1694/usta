import ast
import os
import subprocess
import sys
import unittest

MODULES = ["duration", "cron", "version_range", "table", "pathglob", "settings"]
OWN_TESTS = 5
SECONDS = 180
SHOWN = 8


class Collector(unittest.TestResult):
    def __init__(self):
        super().__init__()
        self.wrong = []

    def note(self, test, error):
        text = str(error[1]).strip().split("\n")[0]
        self.wrong.append(f"{test}: {error[0].__name__}: {text}"[:300])

    def addFailure(self, test, error):
        super().addFailure(test, error)
        self.note(test, error)

    def addError(self, test, error):
        super().addError(test, error)
        self.note(test, error)

    def addSubTest(self, test, subtest, error):
        super().addSubTest(test, subtest, error)
        if error is not None:
            self.note(subtest, error)


def run_cases(module):
    suite = unittest.defaultTestLoader.loadTestsFromName(module + "_cases")
    result = Collector()
    suite.run(result)
    for line in result.wrong[:SHOWN]:
        print(f"{module}: " + " ".join(line.split()))
    if len(result.wrong) > SHOWN:
        print(f"{module}: and {len(result.wrong) - SHOWN} more")
    return 1 if result.wrong or not result.testsRun else 0


def count_own_tests(module):
    name = f"tests.test_{module}"
    if not os.path.isfile(os.path.join("tests", f"test_{module}.py")):
        print(f"{module}: tests/test_{module}.py is missing")
        return 1
    count = unittest.defaultTestLoader.loadTestsFromName(name).countTestCases()
    if count < OWN_TESTS:
        print(f"{module}: tests/test_{module}.py has {count} test methods, {OWN_TESTS} are asked for")
        return 1
    return 0


def foreign_imports(module):
    with open(os.path.join("textforms", f"{module}.py"), encoding="utf-8") as source:
        tree = ast.parse(source.read())
    others = [other for other in MODULES if other != module]
    names = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            names.update(alias.name for alias in node.names)
        if isinstance(node, ast.ImportFrom):
            base = node.module or ""
            if node.level:
                base = "textforms." + base if base else "textforms"
            names.add(base)
            names.update(f"{base}.{alias.name}" for alias in node.names)
    used = [other for other in others if f"textforms.{other}" in names]
    if used:
        print(f"{module}: imports {', '.join(used)}")
    return 1 if used else 0


def run_apart(repository, cases, module):
    path = os.pathsep.join([repository, cases])
    environment = dict(os.environ, PYTHONPATH=path, PYTHONDONTWRITEBYTECODE="1")
    try:
        done = subprocess.run(
            [sys.executable, os.path.abspath(__file__), "--module", module],
            cwd=repository,
            env=environment,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            timeout=SECONDS,
        )
    except subprocess.TimeoutExpired:
        print(f"{module}: the hidden tests did not finish in {SECONDS} seconds")
        return 1
    output = done.stdout.decode(errors="replace").strip()
    if output:
        print(output)
    elif done.returncode:
        print(f"{module}: " + (done.stderr.decode(errors="replace").strip().split("\n") or [""])[-1])
    return done.returncode


def main():
    if sys.argv[1] == "--module":
        module = sys.argv[2]
        codes = [run_cases(module), count_own_tests(module), foreign_imports(module)]
        return max(codes)
    return max([1 if run_apart(sys.argv[1], sys.argv[2], module) else 0 for module in MODULES])


if __name__ == "__main__":
    sys.exit(main())
