const BEGINS: [&str; 5] = ["Ran ", "Executed ", "# tests ", "ℹ tests ", "collected "];
const RAN_NONE: [&str; 6] = [
    "no tests ran",
    "No tests ran",
    "No tests found",
    "No test files found",
    "No tests match",
    "no tests to run",
];
const OF_CARGO: &str = "test result:";
const OF_JEST: &str = "Tests:";
const OF_GO: &str = "ok";
const NO_FILES: &str = "[no test files]";
const WHOLE_OUTPUT: usize = 8_000;

fn leading(text: &str) -> Option<u64> {
    let ends = text.find(|sign: char| !sign.is_ascii_digit());
    text[..ends.unwrap_or(text.len())].parse().ok()
}

fn before(line: &str, sign: &str) -> Option<u64> {
    let text = line.split_once(sign)?.0;
    let digits = text.rsplit(|sign: char| !sign.is_ascii_digit()).next()?;
    digits.parse().ok()
}

fn in_a_line(line: &str) -> Option<u64> {
    let line = line.trim();
    if line.starts_with(OF_CARGO) {
        return Some(before(line, " passed")? + before(line, " failed").unwrap_or_default());
    }
    if line.starts_with(OF_JEST) {
        return before(line, " total");
    }
    if let Some(rest) = BEGINS.iter().find_map(|sign| line.strip_prefix(sign)) {
        return leading(rest);
    }
    if line.contains(NO_FILES) || RAN_NONE.iter().any(|sign| line.contains(sign)) {
        return Some(0);
    }
    if line.split_whitespace().next() == Some(OF_GO) {
        return Some(1);
    }
    before(line, " tests run")
}

pub(super) fn no_test_ran(output: &str) -> bool {
    let counts: Vec<u64> = output.lines().filter_map(in_a_line).collect();
    output.len() < WHOLE_OUTPUT && !counts.is_empty() && counts.iter().all(|count| *count == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_without_a_single_test_is_seen() {
        for output in [
            "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 12 filtered out",
            "testing: warning: no tests to run\nPASS\nok  \tshop\t0.01s [no tests to run]",
            "?   \tshop\t[no test files]",
            "\nRan 0 tests in 0.000s\n\nOK",
            "No tests found, exiting with code 0",
            "Tests:       0 total",
            "ℹ tests 0\nℹ pass 0",
            "     Summary [   0.001s] 0 tests run: 0 passed, 9 skipped",
        ] {
            assert!(no_test_ran(output), "{output}");
        }
    }

    #[test]
    fn a_single_test_is_enough_and_silence_says_nothing() {
        for output in [
            "test result: ok. 3 passed; 0 failed\n   Doc-tests shop\n\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed",
            "ok  \tshop\t0.01s\n?   \tshop/cmd\t[no test files]",
            "Ran 10 tests in 0.1s",
            "Tests:       1 skipped, 4 passed, 5 total",
            "ok",
            "",
            "5 passed in 0.10s",
        ] {
            assert!(!no_test_ran(output), "{output}");
        }
        let cut = format!("{}\ntest result: ok. 0 passed; 0 failed", "x".repeat(9_000));
        assert!(!no_test_ran(&cut), "the beginning is not known");
    }
}
