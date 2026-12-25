use super::*;

fn read(command: &str, passed: Option<bool>) -> Reading {
    super::read(command, passed, &Place::default())
}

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

#[test]
fn a_run_knows_its_folder_and_how_much_of_it_it_took() {
    let place = Place::at(PathBuf::from("/shop"));
    let run = |command: &str| {
        let checks = super::read(command, Some(true), &place).checks;
        let checks = checks.into_iter();
        let told = checks.map(|check| (check.suites.concat(), check.is_part));
        told.collect::<Vec<_>>()
    };
    for (command, suite, is_part) in [
        ("cargo test", "cargo test @ /shop", false),
        ("cd /shop && cargo test", "cargo test @ /shop", false),
        ("cargo test cart", "cargo test @ /shop", true),
        ("cd api && cargo test", "cargo test @ /shop/api", true),
        ("cd api\nnpm run test", "npm test @ /shop/api", true),
        ("cd ~/shop && cargo test", "cargo test @ ?", true),
    ] {
        assert_eq!(run(command), [(suite.to_owned(), is_part)], "{command}");
    }
    let both = run("cargo clippy && cargo test -p api");
    let suites = [("cargo clippy", false), ("cargo test", true)];
    let suites = suites.map(|(runner, is_part)| (format!("{runner} @ /shop"), is_part));
    assert_eq!(both, suites);
    let failed = super::read("cargo clippy && cargo test", Some(false), &place);
    assert_eq!(failed.checks[0].suites.len(), 2);
}

#[test]
fn a_shell_stays_where_a_command_left_it() {
    let place = Place::at(PathBuf::from("/shop"));
    let stands = |command: &str, passed| super::read(command, passed, &place).stands;
    let api = Some(PathBuf::from("/shop/api"));
    assert_eq!(stands("cd api && ls", Some(true)), api);
    assert_eq!(stands("cd api && ls", Some(false)), None);
    assert_eq!(stands("ls", Some(true)), Some(PathBuf::from("/shop")));
}
