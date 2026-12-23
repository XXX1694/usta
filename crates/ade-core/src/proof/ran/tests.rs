use super::*;

fn known(command: &str, passed: bool) -> Vec<String> {
    let checks = read(command, Some(passed)).checks.into_iter();
    checks.map(|check| check.command).collect()
}

#[test]
fn only_a_check_whose_own_result_is_known_counts() {
    for (command, wanted) in [
        ("cargo test -p shop", vec!["cargo test -p shop"]),
        (
            "cd app && CI=1 npm test && git status",
            vec!["cd app && CI=1 npm test"],
        ),
        ("ls; python3 -m unittest", vec!["python3 -m unittest"]),
        ("ls\nnpm test 2>&1\n", vec!["npm test"]),
        (
            "npm test &&\n  npm run lint",
            vec!["npm test", "npm run lint"],
        ),
        ("pytest -k 'a; b | c'", vec!["pytest -k 'a; b | c'"]),
        ("cargo test > /tmp/log 2>&1", vec!["cargo test"]),
    ] {
        assert_eq!(known(command, true), wanted, "{command}");
    }
    for command in [
        "python3 -m unittest 2>&1 | tail -4",
        "cargo test; echo done",
        "cargo test\necho done",
        "cat tests/test_reports.py",
        "cargo test || true",
        "cargo test &",
        "cargo test <<EOF\nEOF",
        "cargo test 'open",
        "echo \"a\n&& cargo test\"",
        "true # && cargo test",
        "[ -f go ] || exit 0\ncargo test",
        "! cargo test",
        "tscribe notes",
        "tsc --version",
        "pnpm run dev",
    ] {
        assert_eq!(known(command, true), [""; 0], "{command}");
        assert_eq!(known(command, false), [""; 0], "{command} failed");
    }
}

#[test]
fn a_chain_that_failed_failed_as_a_whole() {
    let chain = "npm test && npm run lint";
    assert_eq!(known(chain, false), [chain]);
    assert_eq!(known("cd app && npm test", false), ["cd app && npm test"]);
    assert_eq!(known("ls; npm test", false), ["npm test"]);
    assert_eq!(known("set -e\n./prepare.sh\nnpm test", false), [""; 0]);
    assert_eq!(known("set -e\n./prepare.sh\nnpm test", true), ["npm test"]);
}

#[test]
fn a_command_is_read_only_when_every_step_plainly_is() {
    for command in [
        "ls -la src | sort | uniq -c",
        "rg --pretty total src",
        "sed -n -e '/how we/p' a.txt",
        "git -C app status --short",
        "FOO=1",
        "npm test | tail -3",
        "python3 --version && go version",
    ] {
        assert!(!read(command, None).may_change, "{command}");
    }
    for command in [
        "make",
        "sort -uo a.txt a.txt",
        "sed -Ei.bak s/a/b/ a.txt",
        "sed --in-place s/a/b/ a.txt",
        "sed -n '/a/w b.txt' a.txt",
        "find . -execdir rm {} +",
        "find . -fprint0 list",
        "git diff --output=a.patch",
        "git stash",
        "git -c core.pager=./x log",
        "grep a b | tee c",
        "ls | xargs rm",
        "echo $(./generate.sh)",
        "cargo clippy --fix",
        "$TOOL run",
    ] {
        assert!(read(command, None).may_change, "{command}");
    }
}

#[test]
fn a_runner_that_runs_nothing_proves_nothing() {
    for command in [
        "npx tsc --version",
        "cargo test -- --list",
        "cargo test --no-run",
        "pytest --collect-only",
        "npx jest --listTests",
        "npx tsc --init",
        "npx tsc -v",
        "pytest --co",
        "mypy -V src",
        "go test -list .",
        "go test -list=. ./...",
        "npx eslint -v",
        "npx jest -v",
        "npx vitest -v",
    ] {
        let reading = read(command, Some(true));
        assert!(reading.checks.is_empty(), "{command}");
    }
    for command in [
        "pytest -v",
        "go test -v ./...",
        "python3 -m unittest -v",
        "flutter test -v",
        "swift test -v",
        "mypy -v src",
        "ruff check -v",
    ] {
        assert_eq!(read(command, Some(true)).checks.len(), 1, "{command}");
    }
}
