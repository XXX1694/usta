use super::shell::{Statement, Step, statements};

const RUNNERS: [&str; 41] = [
    "cargo test",
    "cargo nextest",
    "cargo clippy",
    "cargo check",
    "cargo build",
    "npm test",
    "npm run test",
    "npm run lint",
    "npm run build",
    "npm run typecheck",
    "pnpm test",
    "pnpm lint",
    "pnpm run test",
    "pnpm run lint",
    "pnpm run build",
    "pnpm run typecheck",
    "yarn test",
    "yarn lint",
    "bun test",
    "node --test",
    "npx vitest",
    "npx jest",
    "npx tsc",
    "npx eslint",
    "tsc",
    "python -m unittest",
    "python3 -m unittest",
    "python -m pytest",
    "python3 -m pytest",
    "pytest",
    "ruff check",
    "mypy",
    "go test",
    "go vet",
    "flutter test",
    "flutter analyze",
    "dart test",
    "dart analyze",
    "swift test",
    "xcodebuild test",
    "make test",
];
const RUNS_NOTHING: [&str; 9] = [
    "--version",
    "--help",
    "-h",
    "--list",
    "--listTests",
    "--collect-only",
    "--no-run",
    "--init",
    "--showConfig",
];
const REWRITES: [&str; 6] = [
    "--fix",
    "--write",
    "-u",
    "--updateSnapshot",
    "--update-snapshots",
    "--snapshot-update",
];
const READERS: [&str; 30] = [
    "ls", "cat", "head", "tail", "wc", "grep", "echo", "printf", "pwd", "which", "cd", "true",
    "false", "test", "[", "cut", "tr", "diff", "cmp", "stat", "du", "df", "basename", "dirname",
    "realpath", "readlink", "jq", "type", "sleep", "ps",
];
const GIT_READERS: [&str; 14] = [
    "status",
    "diff",
    "log",
    "show",
    "ls-files",
    "grep",
    "blame",
    "rev-parse",
    "rev-list",
    "describe",
    "cat-file",
    "ls-tree",
    "merge-base",
    "shortlog",
];
const FIND_ACTS: [&str; 5] = ["-exec", "-ok", "-delete", "-fprint", "-fls"];
const LEAVES_EARLY: [&str; 4] = ["exit", "return", "exec", "trap"];

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Known {
    pub(super) command: String,
    pub(super) is_followed_by_a_change: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Reading {
    pub(super) may_change: bool,
    pub(super) whole: String,
    pub(super) checks: Vec<Known>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Check,
    Look,
    Change,
}

pub(super) fn read(command: &str, passed: Option<bool>) -> Reading {
    let Some(script) = statements(command) else {
        return Reading {
            may_change: true,
            ..Reading::default()
        };
    };
    let mut reading = Reading {
        may_change: script.iter().any(changes_something),
        ..Reading::default()
    };
    if let (Some(passed), Some((last, earlier))) = (passed, script.split_last())
        && last.is_plain_chain
        && !last.is_background
        && last.steps.iter().any(|step| kind(step) == Kind::Check)
        && !script
            .iter()
            .any(|statement| leaves_early(statement, passed))
    {
        reading.whole = chain(earlier, &last.steps);
        reading.checks = if passed {
            each_check(earlier, &last.steps)
        } else {
            vec![Known {
                command: reading.whole.clone(),
                is_followed_by_a_change: false,
            }]
        };
    }
    reading
}

fn each_check(earlier: &[Statement], steps: &[Step]) -> Vec<Known> {
    let changes_beside = earlier
        .iter()
        .any(|statement| statement.is_background && changes_something(statement));
    let checks = steps.iter().enumerate();
    checks
        .filter(|(_, step)| kind(step) == Kind::Check)
        .map(|(at, step)| {
            let before = steps[..at].iter().filter(|step| is_a_move(step));
            let path: Vec<&Step> = before.chain([step]).collect();
            Known {
                command: chain(earlier, path),
                is_followed_by_a_change: changes_beside
                    || steps[at + 1..]
                        .iter()
                        .any(|step| kind(step) == Kind::Change),
            }
        })
        .collect()
}

fn chain<'a>(earlier: &'a [Statement], steps: impl IntoIterator<Item = &'a Step>) -> String {
    let moves = earlier
        .iter()
        .flat_map(|statement| &statement.steps)
        .filter(|step| is_a_move(step));
    let steps: Vec<&str> = moves.chain(steps).map(|step| step.text.as_str()).collect();
    steps.join(" && ")
}

fn changes_something(statement: &Statement) -> bool {
    statement
        .steps
        .iter()
        .any(|step| kind(step) == Kind::Change)
}

fn leaves_early(statement: &Statement, passed: bool) -> bool {
    statement.steps.iter().any(|step| {
        let program = called(step).first().map_or("", String::as_str);
        LEAVES_EARLY.contains(&program) || (program == "set" && !passed)
    })
}

fn is_a_move(step: &Step) -> bool {
    called(step).first().is_some_and(|program| program == "cd")
}

fn called(step: &Step) -> &[String] {
    let is_a_setting = |word: &String| {
        let name = word.split_once('=').map_or("", |(name, _)| name);
        let is_named = |sign: char| sign.is_ascii_alphanumeric() || sign == '_';
        !name.is_empty() && name.chars().all(is_named)
    };
    let settings = step.words.iter().take_while(|word| is_a_setting(word));
    &step.words[settings.count()..]
}

fn kind(step: &Step) -> Kind {
    let words: Vec<&str> = called(step).iter().map(String::as_str).collect();
    if asks_about_itself(&words) && !step.writes {
        Kind::Look
    } else if is_a_check(&words) {
        Kind::Check
    } else if step.writes || !only_reads(&words) {
        Kind::Change
    } else {
        Kind::Look
    }
}

fn is_a_check(words: &[&str]) -> bool {
    let is_run = |runner: &&str| {
        let mut words = words.iter();
        runner.split(' ').all(|part| words.next() == Some(&part))
    };
    let is_refused = |word: &&str| REWRITES.contains(word) || RUNS_NOTHING.contains(word);
    RUNNERS.iter().any(is_run) && !words.iter().any(is_refused)
}

fn asks_about_itself(words: &[&str]) -> bool {
    matches!(
        words,
        [_, "--version" | "--help"]
            | ["node" | "npm" | "pnpm" | "yarn" | "bun", "-v"]
            | ["cargo" | "rustc" | "python" | "python3", "-V"]
            | ["go", "version"]
    )
}

fn only_reads(words: &[&str]) -> bool {
    let Some((program, rest)) = words.split_first() else {
        return true;
    };
    let has = |starts: &[&str]| {
        rest.iter()
            .any(|word| starts.iter().any(|start| word.starts_with(start)))
    };
    match *program {
        "find" => !has(&FIND_ACTS),
        "rg" => !rest.contains(&"--pre") && !has(&["--pre="]),
        "sort" => !rest
            .iter()
            .any(|word| word.starts_with('-') && word.contains('o')),
        "uniq" => rest.iter().all(|word| word.starts_with('-')),
        "sed" => sed_only_reads(rest),
        "git" => git_only_reads(rest),
        program => READERS.contains(&program),
    }
}

fn sed_only_reads(rest: &[&str]) -> bool {
    !rest.iter().any(|word| match word.strip_prefix('-') {
        Some(long) if long.starts_with('-') => long.starts_with("-i") || long.starts_with("-f"),
        Some(short) => short.contains(['i', 'I', 'f']),
        None => writes_from_a_script(word),
    })
}

fn writes_from_a_script(script: &str) -> bool {
    script.match_indices(['w', 'W']).any(|(at, _)| {
        let is_apart = !script[..at].ends_with(|sign: char| sign.is_alphabetic());
        is_apart && script[at + 1..].starts_with(' ')
    })
}

fn git_only_reads(rest: &[&str]) -> bool {
    match rest {
        ["-C", _, rest @ ..] | ["--no-pager" | "-P" | "--no-optional-locks", rest @ ..] => {
            git_only_reads(rest)
        }
        ["branch"]
        | ["branch", "--show-current" | "-a" | "-r" | "-v" | "-vv"]
        | ["remote"]
        | ["remote", "-v"]
        | ["stash" | "worktree", "list", ..] => true,
        [command, rest @ ..] => {
            let writes = |word: &&str| {
                ["--out", "--open", "-O"]
                    .iter()
                    .any(|it| word.starts_with(it))
            };
            GIT_READERS.contains(command) && !rest.iter().any(writes)
        }
        [] => true,
    }
}

#[cfg(test)]
mod tests {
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
        ] {
            let reading = read(command, Some(true));
            assert!(reading.checks.is_empty(), "{command}");
        }
    }
}
