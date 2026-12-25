use super::*;

fn step(words: &[&str], writes: &[&str]) -> Step {
    Step {
        words: words.iter().map(|word| (*word).to_owned()).collect(),
        writes: writes.iter().map(|path| (*path).to_owned()).collect(),
        ..Step::default()
    }
}

fn fed(words: &[&str], writes: &[&str], given: &str) -> Step {
    Step {
        given: vec![given.to_owned()],
        ..step(words, writes)
    }
}

#[test]
fn a_command_line_is_split_into_its_steps() {
    assert_eq!(
        steps("cd src && cat a.rs|grep 'x > y' ; ls"),
        Some(vec![
            step(&["cd", "src"], &[]),
            step(&["cat", "a.rs"], &[]),
            step(&["grep", "x > y"], &[]),
            step(&["ls"], &[]),
        ])
    );
}

#[test]
fn redirects_name_the_files_they_write() {
    assert_eq!(
        steps("make 2>&1 >out.txt 2> err.log < in.rs"),
        Some(vec![step(&["make"], &["out.txt", "err.log"])])
    );
    assert_eq!(
        steps("run &> all.log; run >> more.log; run >| hard.log; run >& both.log"),
        Some(vec![
            step(&["run"], &["all.log"]),
            step(&["run"], &["more.log"]),
            step(&["run"], &["hard.log"]),
            step(&["run"], &["both.log"]),
        ])
    );
    assert_eq!(steps("exec 3>&-"), Some(vec![step(&["exec"], &[])]));
}

#[test]
fn arrows_and_comparisons_are_not_redirects() {
    for command in ["echo a->b.rs", "echo x=>y.rs", "[[ a > b.rs && c > d.rs ]]"] {
        let found = steps(command).unwrap();
        assert!(found.iter().all(|step| step.writes.is_empty()), "{command}");
    }
    assert_eq!(steps("(( a > b ))"), Some(Vec::new()));
    assert_eq!(
        steps("echo $(( 1 << 2 )) > n"),
        Some(vec![step(&["echo", "$()"], &["n"])])
    );
}

#[test]
fn heredoc_bodies_are_not_commands() {
    assert_eq!(
        steps("cat > a.rs <<'EOF'\nsed -i x > b.rs\n`\n'\nEOF\nls"),
        Some(vec![
            fed(&["cat"], &["a.rs"], "sed -i x > b.rs\n`\n'\n"),
            step(&["ls"], &[])
        ])
    );
    assert_eq!(
        steps("git commit -m \"$(cat <<-EOF\n\tdon't > c.rs\n\tEOF\n)\" && ls"),
        Some(vec![
            fed(&["cat"], &[], "don't > c.rs\n"),
            step(&["git", "commit", "-m", "$()"], &[]),
            step(&["ls"], &[]),
        ])
    );
    assert_eq!(
        steps("cat <<< 'a > b.rs'"),
        Some(vec![fed(&["cat"], &[], "a > b.rs")])
    );
    assert_eq!(
        steps("ssh a <<A | sh <<B\none\nA\ntwo\nB\n"),
        Some(vec![
            fed(&["ssh", "a"], &[], "one\n"),
            fed(&["sh"], &[], "two\n")
        ])
    );
}

#[test]
fn substitutions_and_subshells_are_read_as_steps_of_their_own() {
    assert_eq!(
        steps("echo \"$(date > d.txt)\" `id`"),
        Some(vec![
            step(&["date"], &["d.txt"]),
            step(&["id"], &[]),
            step(&["echo", "$()", "$()"], &[]),
        ])
    );
    assert_eq!(
        steps("(ls > l.txt) | tee >(wc) <(pwd)"),
        Some(vec![
            step(&["ls"], &["l.txt"]),
            step(&["wc"], &[]),
            step(&["pwd"], &[]),
            step(&["tee", "$()", "$()"], &[]),
        ])
    );
}

#[test]
fn quotes_escapes_and_variables_stay_in_their_word() {
    assert_eq!(
        steps(r#"a b\ c "d \"e\"" 'f'"g" $'h\'i' ${j:-k l} "$m/n" # o > p.rs"#),
        Some(vec![step(
            &["a", "b c", "d \"e\"", "fg", "h'i", "${j:-k l}", "$m/n"],
            &[]
        )])
    );
}

#[test]
fn what_cannot_be_read_is_left_alone() {
    for command in [
        "echo 'open",
        "echo \"open",
        "echo $(ls",
        "echo ${a",
        "echo `ls",
    ] {
        assert_eq!(steps(command), None, "{command}");
    }
    assert_eq!(steps(&"$(".repeat(5_000)), None);
    assert_eq!(steps(&"(".repeat(5_000)), None);
    assert_eq!(steps(""), Some(Vec::new()));
}

#[test]
fn a_line_break_written_by_its_letter_parts_two_commands() {
    assert_eq!(
        steps("sh -c $'cd x\\nls\\t-l'"),
        Some(vec![step(&["sh", "-c", "cd x\nls\t-l"], &[])])
    );
}
