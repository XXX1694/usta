use std::collections::HashSet;

const LONGEST_BLOCK: usize = 16;
const LONGEST_LINE: usize = 400;
const ENDING_LINES: usize = 6;
const CUT: &str = " […]";
const STARTS: [&str; 17] = [
    "error[",
    "error:",
    "error -",
    "fatal:",
    "fatal error",
    "traceback (most recent call last)",
    "fail:",
    "failed:",
    "fail ",
    "failures:",
    "---- ",
    "not ok ",
    "✖ ",
    "✗ ",
    "× ",
    "● ",
    "e   ",
];
const INSIDE: [&str; 9] = [
    ": error",
    ": fatal",
    " error ts",
    " - error ",
    "panicked at",
    "assertionerror",
    "exception:",
    "undefined reference",
    " • error • ",
];
const COUNTS: [&str; 3] = ["0 failed", "0 errors", "0 failures"];

pub(super) struct Digest {
    pub(super) text: String,
    pub(super) is_whole: bool,
}

pub(super) fn digest(output: &str, limit: usize) -> Digest {
    let output = output.trim();
    if output.len() <= limit {
        return Digest {
            text: output.to_owned(),
            is_whole: true,
        };
    }
    let lines: Vec<&str> = output.lines().collect();
    let blocks = blocks(&lines);
    let text = if blocks.is_empty() {
        super::ending(output, limit).trim_start().to_owned()
    } else {
        first_of(&lines, &blocks, limit)
    };
    Digest {
        text,
        is_whole: false,
    }
}

#[derive(Clone, Copy, Debug)]
struct Block {
    from: usize,
    to: usize,
}

fn blocks(lines: &[&str]) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut seen = HashSet::new();
    let mut at = 0;
    while at < lines.len() {
        if !tells_an_error(lines[at]) {
            at += 1;
            continue;
        }
        let from = at;
        at += 1;
        while at < lines.len()
            && at - from < LONGEST_BLOCK
            && !lines[at].trim().is_empty()
            && !(tells_an_error(lines[at]) && at - from > 1)
        {
            at += 1;
        }
        if seen.insert(gist(&lines[from..at])) {
            blocks.push(Block { from, to: at });
        }
    }
    blocks
}

fn tells_an_error(line: &str) -> bool {
    let line = line.trim_start().to_lowercase();
    !COUNTS.iter().any(|count| line.contains(count))
        && (STARTS.iter().any(|sign| line.starts_with(sign))
            || INSIDE.iter().any(|sign| line.contains(sign)))
}

fn gist(lines: &[&str]) -> String {
    lines
        .iter()
        .take(2)
        .flat_map(|line| line.trim().chars())
        .filter(|sign| !sign.is_ascii_digit())
        .collect()
}

fn first_of(lines: &[&str], blocks: &[Block], limit: usize) -> String {
    let ending_from = lines.len().saturating_sub(ENDING_LINES);
    let room = limit.saturating_sub(written(&lines[ending_from..]).len());
    let mut text = String::new();
    let mut told = 0;
    let mut reached = 0;
    for block in blocks {
        let block_text = written(&lines[block.from..block.to]);
        if told > 0 && text.len() + block_text.len() > room {
            break;
        }
        if told > 0 {
            text.push('\n');
        }
        text.push_str(super::beginning(&block_text, room));
        told += 1;
        reached = block.to;
    }
    if told < blocks.len() {
        text.push_str(&format!("\n[{} more left out]\n", blocks.len() - told));
    }
    let ending = written(&lines[ending_from.max(reached)..]);
    if !ending.trim().is_empty() {
        text.push('\n');
        text.push_str(ending.trim_start_matches('\n'));
    }
    text.trim_end().to_owned()
}

fn written(lines: &[&str]) -> String {
    let mut text = String::new();
    for line in lines {
        let shown = super::beginning(line, LONGEST_LINE);
        text.push_str(shown);
        if shown.len() < line.len() {
            text.push_str(CUT);
        }
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMIT: usize = 3_000;

    fn cargo_log() -> String {
        let mut log = String::new();
        for number in 0..400 {
            log.push_str(&format!("   Compiling dependency-{number} v1.0.{number}\n"));
        }
        log.push_str("error[E0308]: mismatched types\n  --> src/cart.rs:41:9\n   |\n41 |         total\n   |         ^^^^^ expected `u64`, found `f64`\n\n");
        for number in 0..60 {
            log.push_str(&format!(
                "warning: unused variable: `x{number}`\n  --> src/lib.rs:{number}:9\n\n"
            ));
        }
        log.push_str("error: could not compile `shop` (lib) due to 1 previous error\n");
        log
    }

    #[test]
    fn a_short_output_is_told_whole() {
        let told = digest("lint: unused import\n", LIMIT);
        assert_eq!(told.text, "lint: unused import");
        assert!(told.is_whole);
    }

    #[test]
    fn the_error_is_told_and_the_noise_around_it_is_not() {
        let log = cargo_log();
        let told = digest(&log, LIMIT);
        assert!(!told.is_whole);
        assert!(
            told.text
                .starts_with("error[E0308]: mismatched types\n  --> src/cart.rs:41:9")
        );
        assert!(told.text.contains("expected `u64`, found `f64`"));
        assert!(told.text.ends_with("due to 1 previous error"));
        assert!(!told.text.contains("Compiling"));
        assert!(told.text.len() < 700, "{}", told.text.len());
    }

    #[test]
    fn the_same_error_in_many_places_is_told_once_and_the_rest_is_counted() {
        let same: String = (0..200)
            .map(|line| format!("src/a.ts({line},5): error TS2304: Cannot find name 'cart'.\n\n"))
            .collect();
        let told = digest(&same, LIMIT);
        assert_eq!(told.text.matches("TS2304").count(), 4, "{}", told.text);
        let many: String = (0..200_u8)
            .map(|at| {
                let name = "abcdefghij"
                    .chars()
                    .cycle()
                    .skip(usize::from(at % 10))
                    .take(usize::from(at / 10) + 3);
                format!(
                    "error: no `{}` here\n  detail {}\n\n",
                    name.collect::<String>(),
                    "x".repeat(60)
                )
            })
            .collect();
        let told = digest(&many, LIMIT);
        assert!(told.text.contains(" more left out]"), "{}", told.text);
        assert!(told.text.len() <= LIMIT + 40, "{}", told.text.len());
    }

    #[test]
    fn a_python_failure_keeps_its_traceback() {
        let mut log = "test_a (tests.A) ... ok\n".repeat(300);
        log.push_str("======\nFAIL: test_total (tests.Cart)\n------\nTraceback (most recent call last):\n  File \"tests.py\", line 9, in test_total\n    self.assertEqual(total([1, 2]), 4)\nAssertionError: 3 != 4\n\n------\nRan 301 tests in 0.01s\n\nFAILED (failures=1)\n");
        let told = digest(&log, LIMIT).text;
        assert!(told.starts_with("FAIL: test_total (tests.Cart)"), "{told}");
        assert!(told.contains("AssertionError: 3 != 4"));
        assert!(told.ends_with("FAILED (failures=1)"));
        assert!(!told.contains("... ok"));
    }

    #[test]
    fn an_output_without_a_known_sign_keeps_its_end() {
        let log = "a line nobody can read\n".repeat(2_000) + "THE-END";
        let told = digest(&log, LIMIT).text;
        assert!(told.len() <= LIMIT);
        assert!(told.ends_with("THE-END"));
    }

    #[test]
    fn one_endless_line_does_not_fill_the_answer() {
        let log = format!("{}\nerror: {}\n", "x\n".repeat(3_000), "y".repeat(50_000));
        let told = digest(&log, LIMIT).text;
        assert!(told.len() < 1_000, "{}", told.len());
        assert!(told.contains("[…]"));
    }
}
