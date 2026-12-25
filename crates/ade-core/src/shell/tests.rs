use super::*;

fn texts(command: &str) -> Vec<Vec<String>> {
    let read = statements(command).unwrap_or_default();
    read.into_iter()
        .map(|statement| statement.steps.into_iter().map(|step| step.text).collect())
        .collect()
}

#[test]
fn separators_count_only_outside_quotes() {
    for (command, wanted) in [
        ("a; b && c", vec![vec!["a"], vec!["b", "c"]]),
        ("a 'x; y' \"p && q\"", vec![vec!["a 'x; y' \"p && q\""]]),
        (r"a x\;y \| z", vec![vec![r"a x\;y \| z"]]),
        ("a &&\n b\nc", vec![vec!["a", "b"], vec!["c"]]),
        ("a \\\n  --long", vec![vec!["a --long"]]),
        ("a # b; it's\nc", vec![vec!["a"], vec!["c"]]),
        (
            "a 2>&1 | b >&2 & c &> /dev/null",
            vec![vec!["a", "b"], vec!["c"]],
        ),
        ("a;", vec![vec!["a"]]),
    ] {
        assert_eq!(texts(command), wanted, "{command}");
    }
}

#[test]
fn a_group_is_the_steps_inside_it_when_it_may_be_read() {
    let read = |command: &str| {
        with_groups(command).map(|script| {
            let steps = script.into_iter().flat_map(|statement| statement.steps);
            steps.map(|step| step.text).collect::<Vec<_>>()
        })
    };
    for (command, wanted) in [
        ("(cd a && b c)", vec!["cd a", "b c"]),
        ("{ a; b; } | c", vec!["a", "b", "c"]),
        ("(a) || b", vec!["a", "b"]),
        ("f() { a b; }; f", vec!["f", "a b", "f"]),
        ("case x in y) a;; esac", vec!["case x in y", "a", "esac"]),
        ("a {b,c} HEAD^{tree}", vec!["a {b,c} HEAD^{tree}"]),
    ] {
        assert_eq!(
            read(command),
            Some(wanted.into_iter().map(str::to_owned).collect()),
            "{command}"
        );
    }
    for command in [
        "a $(b)",
        "a <(b)",
        "a >(b)",
        "a=(b c)",
        "a \"$(b)\"",
        "a `b`",
    ] {
        assert_eq!(read(command), None, "{command}");
    }
}

#[test]
fn a_step_knows_what_it_writes_into_and_who_feeds_it() {
    let script = statements("a > b 2>&1 | c >> 'd e' || f").unwrap();
    let steps: Vec<(&[String], bool)> = script[0]
        .steps
        .iter()
        .map(|step| (step.into.as_slice(), step.is_fed))
        .collect();
    let into = ["b".to_owned(), "d e".to_owned()];
    assert_eq!(
        steps,
        [(&into[..1], false), (&into[1..], true), (&[], false)]
    );
}

#[test]
fn what_cannot_be_read_is_not_guessed() {
    for command in [
        "",
        "a 'open",
        "a \"open",
        "a <<EOF\nb\nEOF",
        "a $(b; c)",
        "a \"$(b)\"",
        "a `b`",
        "(a; b)",
        "a &&",
        "a && ; b",
        "a >",
        "a \\",
    ] {
        assert_eq!(statements(command), None, "{command}");
    }
}

#[test]
fn only_a_redirect_into_a_file_writes() {
    let writes = |command: &str| statements(command).unwrap()[0].steps[0].writes;
    for command in [
        "a > b", "a >>b", "a &>b", "a 2>b", "a >|b", "a >& b", "a <> b",
    ] {
        assert!(writes(command), "{command}");
    }
    for command in [
        "a 2>&1",
        "a >&2",
        "a 2>/dev/null",
        "a < b",
        "a '>' b",
        "a 2>&-",
    ] {
        assert!(!writes(command), "{command}");
    }
}
