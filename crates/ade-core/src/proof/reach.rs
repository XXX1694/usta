use super::ran::RUNNERS;

const HARMLESS: [&str; 39] = [
    "--",
    ".",
    "./...",
    "-v",
    "-vv",
    "--verbose",
    "-q",
    "-quiet",
    "--quiet",
    "--silent",
    "-s",
    "-x",
    "--exitfirst",
    "--fail-fast",
    "--no-fail-fast",
    "--bail",
    "--workspace",
    "--all",
    "--all-targets",
    "--all-features",
    "--no-default-features",
    "--include-ignored",
    "--release",
    "--locked",
    "--offline",
    "--frozen",
    "--nocapture",
    "--no-capture",
    "--show-output",
    "--ci",
    "--no-coverage",
    "--run",
    "--runInBand",
    "--passWithNoTests",
    "--parallel",
    "--recursive",
    "--noEmit",
    "-race",
    "-cover",
];
const SWITCHES: [&str; 4] = ["--coverage", "--watch", "--watchAll", "-count"];
const WITH_A_VALUE: [&str; 28] = [
    "--features",
    "-F",
    "--profile",
    "--target",
    "--target-dir",
    "-j",
    "--jobs",
    "--color",
    "--message-format",
    "--test-threads",
    "-D",
    "-W",
    "-A",
    "--tb",
    "--maxWorkers",
    "--reporter",
    "--max-warnings",
    "--timeout",
    "-timeout",
    "-scheme",
    "-project",
    "-workspace",
    "-destination",
    "-configuration",
    "-sdk",
    "-derivedDataPath",
    "-resultBundlePath",
    "--format",
];
const ITS_OWN_WORDS: [(&str, &str); 4] = [
    ("npx vitest", "run"),
    ("cargo nextest", "run"),
    ("python -m unittest", "discover"),
    ("python3 -m unittest", "discover"),
];
const ALSO_CALLED: [(&str, &str); 7] = [
    ("npm run test", "npm test"),
    ("pnpm run test", "pnpm test"),
    ("pnpm run lint", "pnpm lint"),
    ("python -m pytest", "pytest"),
    ("python3 -m pytest", "pytest"),
    ("python3 -m unittest", "python -m unittest"),
    ("npx tsc", "tsc"),
];
const EVERY_PACKAGE: &str = "./...";
const RUN_TESTS: [&str; 4] = ["test", "vitest", "jest", "unittest"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Reach {
    pub(super) runner: &'static str,
    pub(super) is_whole: bool,
}

pub(super) fn runs(runner: &str, words: &[&str]) -> bool {
    let mut words = words.iter();
    runner.split(' ').all(|part| words.next() == Some(&part))
}

fn is_whole(runner: &str, rest: &[&str]) -> bool {
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        let name = word.split('=').next().unwrap_or_default();
        let is_its_own = ITS_OWN_WORDS.contains(&(runner, *word));
        if HARMLESS.contains(word) || SWITCHES.contains(&name) || is_its_own {
            continue;
        }
        if !WITH_A_VALUE.contains(&name) {
            return false;
        }
        if name == *word {
            words.next();
        }
    }
    !runner.starts_with("go ") || rest.contains(&EVERY_PACKAGE)
}

pub(super) fn of(words: &[&str]) -> Option<Reach> {
    let runners = RUNNERS.iter().filter(|runner| runs(runner, words));
    let runner = runners.max_by_key(|runner| runner.len())?;
    let rest = &words[runner.split(' ').count()..];
    let name = ALSO_CALLED.iter().find(|(called, _)| called == runner);
    Some(Reach {
        runner: name.map_or(*runner, |(_, name)| *name),
        is_whole: is_whole(runner, rest),
    })
}

pub(super) fn runs_tests(runner: &str) -> bool {
    runner == "pytest" || runner.split(' ').any(|word| RUN_TESTS.contains(&word))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reach(command: &str) -> Reach {
        let words: Vec<&str> = command.split(' ').collect();
        of(&words).unwrap()
    }

    #[test]
    fn a_run_of_everything_is_told_from_a_run_of_a_part() {
        for command in [
            "cargo test",
            "cargo test --workspace --quiet -- --nocapture --test-threads 1",
            "cargo test --features driver --no-fail-fast",
            "cargo clippy --workspace --all-targets -- -D warnings",
            "cargo nextest run --all-features",
            "npm test --silent",
            "npm test -- --watchAll=false",
            "npx vitest run",
            "pytest -q --tb=short",
            "python3 -m unittest discover",
            "go test -race ./...",
            "ruff check .",
            "xcodebuild test -scheme Shop -quiet",
        ] {
            assert!(reach(command).is_whole, "{command}");
        }
        for command in [
            "cargo test -p shop",
            "cargo test one_name",
            "cargo test --lib",
            "cargo test -- --skip slow",
            "cargo test --workspace --exclude shop",
            "cargo clippy -p shop",
            "npm test -- cart",
            "npm test --workspace=web",
            "npx vitest run src/cart.test.ts",
            "pytest tests/test_cart.py",
            "pytest -k coupons",
            "go test",
            "go test ./cart",
            "flutter test test/cart_test.dart",
            "swift test --filter Cart",
            "xcodebuild test -scheme Shop -only-testing:ShopTests/Cart",
        ] {
            assert!(!reach(command).is_whole, "{command}");
        }
    }

    #[test]
    fn one_runner_has_one_name() {
        assert_eq!(reach("npm run test").runner, "npm test");
        assert_eq!(reach("python3 -m pytest -q").runner, "pytest");
        assert_eq!(reach("npm run lint").runner, "npm run lint");
        assert!(runs_tests("cargo test") && runs_tests("pytest"));
        assert!(!runs_tests("cargo clippy") && !runs_tests("npm run lint"));
    }
}
