const RUNNERS: [&str; 38] = [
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
    "pnpm run",
    "pnpm lint",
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

pub(super) fn check_in(command: &str, passed: bool) -> Option<&str> {
    let last = command.trim().rsplit(['\n', ';']).next()?;
    if last.contains('|') || command.contains("<<") {
        return None;
    }
    let steps: Vec<&str> = last
        .split("&&")
        .map(str::trim)
        .filter(|step| !step.is_empty() && !step.starts_with("cd "))
        .collect();
    let found = steps.iter().copied().find(|step| is_runner(step))?;
    (passed || steps.len() == 1).then_some(found)
}

fn is_runner(step: &str) -> bool {
    let words = step
        .split_whitespace()
        .skip_while(|word| word.contains('=') && !word.starts_with('-'));
    let step = words.collect::<Vec<_>>().join(" ");
    RUNNERS.iter().any(|runner| {
        step.strip_prefix(runner)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_check_whose_own_result_is_known_counts() {
        for (command, wanted) in [
            ("cargo test -p shop", Some("cargo test -p shop")),
            (
                "cd app && CI=1 npm test && git status",
                Some("CI=1 npm test"),
            ),
            ("ls; python3 -m unittest", Some("python3 -m unittest")),
            ("python3 -m unittest 2>&1 | tail -4", None),
            ("cargo test; echo done", None),
            ("cat tests/test_reports.py", None),
            ("cargo test || true", None),
            ("tscribe notes", None),
        ] {
            assert_eq!(check_in(command, true), wanted, "{command}");
        }
        assert_eq!(check_in("npm test && npm run lint", false), None);
        assert_eq!(check_in("cd app && npm test", false), Some("npm test"));
    }
}
