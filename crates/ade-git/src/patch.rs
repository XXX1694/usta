use std::fmt::Write;

use crate::hunk::{Hunk, LineKind};

const NO_NEWLINE: &str = "\\ No newline at end of file\n";

pub(crate) fn hunk(path: &str, hunk: &Hunk) -> String {
    let mut text = format!("--- {}\n+++ {}\n", name("a/", path), name("b/", path));
    text.push_str(&hunk.header());
    text.push('\n');
    for line in &hunk.lines {
        text.push(match line.kind {
            LineKind::Context => ' ',
            LineKind::Removed => '-',
            LineKind::Added => '+',
        });
        text.push_str(&line.text);
        text.push('\n');
        if line.missing_newline {
            text.push_str(NO_NEWLINE);
        }
    }
    text
}

fn name(prefix: &str, path: &str) -> String {
    let plain = !path
        .bytes()
        .any(|byte| byte < b' ' || matches!(byte, b'"' | b'\\' | 0x7f));
    if plain {
        return format!("{prefix}{path}");
    }
    let mut quoted = format!("\"{prefix}");
    for byte in path.bytes() {
        match byte {
            b'"' => quoted.push_str("\\\""),
            b'\\' => quoted.push_str("\\\\"),
            b'\t' => quoted.push_str("\\t"),
            b'\n' => quoted.push_str("\\n"),
            byte if !(b' '..0x7f).contains(&byte) => {
                let _ = write!(quoted, "\\{byte:03o}");
            }
            byte => quoted.push(char::from(byte)),
        }
    }
    quoted.push('"');
    quoted
}
