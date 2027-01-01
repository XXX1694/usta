use std::fs;
use std::path::{Path, PathBuf};

use crate::script::script;
use crate::walked::Yard;

const WORKFLOW: &str = ".github/workflows/map.yml";
const ANSWERS: &str = r#"echo "$*" > "$0.asked"; cat "$0.last" 2> /dev/null || true"#;
const IS_DOWN: &str = r#"echo "HTTP 502: Bad Gateway (https://api.github.com/graphql)" >&2
exit 1"#;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn workflow() -> String {
    fs::read_to_string(root().join(WORKFLOW)).unwrap()
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn run_of(workflow: &str, id: &str) -> String {
    let named = format!("id: {id}");
    let mut lines = workflow.lines().skip_while(|line| line.trim() != named);
    let run = lines
        .find(|line| line.trim_start().starts_with("run:"))
        .unwrap_or_else(|| panic!("the step {id} runs nothing"));
    let told = run.trim_start().trim_start_matches("run:").trim();
    if told != "|" {
        return told.to_owned();
    }
    let inside = lines.take_while(|line| line.trim().is_empty() || indent(line) > indent(run));
    inside.map(str::trim).collect::<Vec<_>>().join("\n")
}

#[test]
fn the_daily_walk_starts_only_when_beta_moved_since_its_last_green_one() {
    let yard = Yard::with_a_change();
    yard.git(&["add", "-A"]);
    yard.git(&["commit", "-q", "-m", "a day of work"]);
    let now = yard.git(&["rev-parse", "HEAD"]);
    script(&yard.path("bin/gh"), ANSWERS);
    let since = |last: &str, asked: &[&str]| {
        yard.put("bin/gh.last", last);
        let told = yard.runs("scripts/map-since.sh", asked);
        assert!(told.status.success(), "{told:?}");
        String::from_utf8(told.stdout).unwrap()
    };
    assert_eq!(since(&now, &[]), "since=\n");
    assert_eq!(since(&yard.first, &[]), format!("since={}\n", yard.first));
    assert_eq!(since("", &[]), "since=all\n");
    assert_eq!(
        since("0123456789012345678901234567890123456789", &[]),
        "since=all\n"
    );
    assert_eq!(since(&now, &["all"]), "since=all\n");
    let asked = fs::read_to_string(yard.path("bin/gh.asked")).unwrap();
    for word in [
        "run list",
        "--workflow map",
        "--branch beta",
        "--status success",
    ] {
        assert!(asked.contains(word), "{word} in {asked}");
    }
}

#[test]
fn a_github_that_does_not_answer_fails_the_step_and_leaves_no_mark_to_walk_from() {
    let yard = Yard::settled();
    let before = yard.git(&["rev-list", "--max-parents=0", "HEAD"]);
    yard.put("bin/gh.last", &before);
    let step = run_of(&workflow(), "last");
    let mark = yard.path("github-output");
    let asks = |gh: &str| {
        script(&yard.path("bin/gh"), gh);
        fs::write(&mark, "").unwrap();
        let mut bash = yard.command("bash");
        let bash = bash.args(["-e", "-c", &step]).env("ASKED", "");
        let told = bash.env("GITHUB_OUTPUT", &mark).output().unwrap();
        (told.status.success(), fs::read_to_string(&mark).unwrap())
    };
    assert_eq!(asks(ANSWERS), (true, format!("since={before}\n")));
    let (went_well, marked) = asks(IS_DOWN);
    assert!(
        !went_well,
        "the step is green though nobody said where the last walk stood"
    );
    assert_eq!(marked, "", "a mark was left");

    let alone = yard.runs("scripts/map-since.sh", &[]);
    assert_eq!(alone.status.code(), Some(1), "{alone:?}");
    assert!(alone.stdout.is_empty(), "{alone:?}");
}

#[test]
fn the_daily_walk_runs_only_in_the_repository_of_usta() {
    let manifest = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let address = "repository = \"https://github.com/";
    let home = manifest.lines().find_map(|line| line.strip_prefix(address));
    let home = home.unwrap().trim_end_matches('"');
    let workflow = workflow();
    let (_, jobs) = workflow.split_once("\njobs:\n").unwrap();
    let names = jobs
        .lines()
        .filter(|line| indent(line) == 2 && line.ends_with(':'));
    let names: Vec<_> = names
        .map(|line| line.trim().trim_end_matches(':'))
        .collect();
    let (first, later) = names.split_first().unwrap();
    let head = |job: &str| {
        let (_, after) = jobs.split_once(&format!("  {job}:\n")).unwrap();
        after.split_once("    steps:").unwrap().0.to_owned()
    };
    let guard = format!("    if: github.repository == '{home}'\n");
    assert!(head(first).contains(&guard), "{first} runs in a fork too");
    for job in later {
        let waits = format!("    needs: {first}\n");
        assert!(
            head(job).contains(&waits),
            "{job} does not wait for {first}"
        );
    }
}
