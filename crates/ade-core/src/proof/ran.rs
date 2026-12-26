use std::path::PathBuf;

use super::place::{Place, walked};
use super::reach::{self, Reach, runs};
use crate::shell::{Statement, Step, statements};

pub(super) const RUNNERS: [&str; 41] = [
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
const RUNS_NOTHING: [&str; 12] = [
    "--version",
    "--help",
    "-h",
    "--list",
    "--listTests",
    "--collect-only",
    "--no-run",
    "--init",
    "--showConfig",
    "--co",
    "-V",
    "-list",
];
const VERBOSE_WITH_V: [&str; 9] = [
    "pytest", "unittest", "go", "cargo", "dart", "flutter", "swift", "mypy", "ruff",
];
const UPDATES: &str = "-u";
const REWRITES: [&str; 6] = [
    "--fix",
    "--write",
    UPDATES,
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

struct Run {
    suite: String,
    is_part: bool,
    runs_tests: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Known {
    pub(super) command: String,
    pub(super) suites: Vec<String>,
    pub(super) is_part: bool,
    pub(super) runs_tests: bool,
    pub(super) is_followed_by_a_change: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Reading {
    pub(super) may_change: bool,
    pub(super) whole: String,
    pub(super) checks: Vec<Known>,
    pub(super) stands: Option<PathBuf>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Check,
    Look,
    Change,
}

pub(super) fn read(command: &str, passed: Option<bool>, place: &Place) -> Reading {
    let Some(script) = statements(command) else {
        return Reading {
            may_change: true,
            ..Reading::default()
        };
    };
    let mut reading = Reading {
        may_change: script.iter().any(changes_something),
        stands: (passed == Some(true)).then(|| went(place, steps_of(&script))),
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
            each_check(earlier, &last.steps, place)
        } else {
            vec![all_of(earlier, &last.steps, place)]
        };
    }
    reading
}

pub(super) fn rewrites(command: &str) -> bool {
    let script = statements(command).unwrap_or_default();
    let mut steps = steps_of(&script).filter(|step| !is_a_move(step)).peekable();
    steps.peek().is_some() && steps.all(rewrites_files)
}

fn rewrites_files(step: &Step) -> bool {
    let mut flags = called(step).iter().filter_map(|word| {
        let word = word.as_str();
        REWRITES.into_iter().find(|flag| *flag == word)
    });
    flags.any(|flag| flag != UPDATES || reach_of(step).is_some())
}

fn steps_of(script: &[Statement]) -> impl Iterator<Item = &Step> {
    let here = script.iter().filter(|statement| !statement.is_background);
    here.flat_map(|statement| &statement.steps)
}

fn went<'a>(place: &Place, steps: impl Iterator<Item = &'a Step>) -> PathBuf {
    let moves = steps.filter(|step| is_a_move(step));
    moves.fold(place.stands.clone(), |at, step| {
        walked(&at, called(step).get(1).map(String::as_str))
    })
}

fn reach_of(step: &Step) -> Option<Reach> {
    let words: Vec<&str> = called(step).iter().map(String::as_str).collect();
    reach::of(&words)
}

fn run_at(earlier: &[Statement], steps: &[Step], at: usize, place: &Place) -> Option<Run> {
    let step = &steps[at];
    let reach = reach_of(step).filter(|_| kind(step) == Kind::Check)?;
    let there = went(place, steps_of(earlier).chain(&steps[..at]));
    Some(Run {
        suite: format!("{} @ {}", reach.runner, there.display()),
        is_part: !(reach.is_whole && place.is_all_of_it(&there)),
        runs_tests: reach::runs_tests(reach.runner),
    })
}

fn known(command: String, runs: &[Run]) -> Known {
    Known {
        command,
        suites: runs.iter().map(|run| run.suite.clone()).collect(),
        is_part: runs.iter().any(|run| run.is_part),
        runs_tests: !runs.is_empty() && runs.iter().all(|run| run.runs_tests),
        is_followed_by_a_change: false,
    }
}

fn all_of(earlier: &[Statement], steps: &[Step], place: &Place) -> Known {
    let runs = (0..steps.len()).filter_map(|at| run_at(earlier, steps, at, place));
    known(chain(earlier, steps), &runs.collect::<Vec<_>>())
}

pub(super) fn of_the_project(command: &str, place: &Place) -> Option<Known> {
    read(command, Some(false), place).checks.pop()
}

fn each_check(earlier: &[Statement], steps: &[Step], place: &Place) -> Vec<Known> {
    let changes_beside = earlier
        .iter()
        .any(|statement| statement.is_background && changes_something(statement));
    let checks = steps.iter().enumerate();
    checks
        .filter(|(_, step)| kind(step) == Kind::Check)
        .map(|(at, step)| {
            let before = steps[..at].iter().filter(|step| is_a_move(step));
            let path: Vec<&Step> = before.chain([step]).collect();
            let run = run_at(earlier, steps, at, place);
            Known {
                is_followed_by_a_change: changes_beside
                    || steps[at + 1..]
                        .iter()
                        .any(|step| kind(step) == Kind::Change),
                ..known(chain(earlier, path), run.as_slice())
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
    let is_run = |runner: &&str| runs(runner, words);
    let is_refused = |word: &&str| {
        REWRITES.contains(word) || RUNS_NOTHING.contains(word) || word.starts_with("-list=")
    };
    let is_told_more = words.iter().any(|word| VERBOSE_WITH_V.contains(word));
    let tells_its_version = words.contains(&"-v") && !is_told_more;
    RUNNERS.iter().any(is_run) && !words.iter().any(is_refused) && !tells_its_version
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
mod tests;
