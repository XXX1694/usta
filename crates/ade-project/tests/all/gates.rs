#![cfg(unix)]

use std::time::{Duration, Instant};

use ade_core::ProjectId;
use ade_project::gates::{FilesState, Outcome, Progress, plain, run};
use ade_project::{
    Approvals, ApprovedServices, Check, Config, Gates, ProjectError, Standing, standing,
};

const SHELL: &str = "/bin/sh";

fn gates(checks: &[(&str, &str)]) -> Gates {
    Gates::of(checks.iter().map(|(name, line)| Check::new(*name, *line)))
}

#[test]
fn a_config_file_round_trips_and_keeps_what_it_does_not_know() {
    let text = r#"
[run]
setup = "flutter pub get"
dev = "flutter run -d chrome"
preview = "http://localhost:8080"

[gates]
retries = 2

[[gates.check]]
name = "analyze"
run = "flutter analyze"

[[gates.check]]
name = "test"
run = "flutter test"

[devices]
ios = "iPhone 17"
"#;
    let config = Config::parse(text).unwrap();
    assert_eq!(config.run.dev.as_deref(), Some("flutter run -d chrome"));
    assert_eq!(config.gates.retries, 2);
    assert_eq!(config.gates.timeout_seconds, 600);
    assert_eq!(
        config.gates.checks,
        vec![
            Check::new("analyze", "flutter analyze"),
            Check::new("test", "flutter test")
        ]
    );
    let again = Config::parse(&config.to_text().unwrap()).unwrap();
    assert_eq!(again, config);
    assert!(config.to_text().unwrap().contains("iPhone 17"));

    let folder = tempfile::tempdir().unwrap();
    assert_eq!(Config::load(folder.path()).unwrap(), None);
    config.save(folder.path()).unwrap();
    assert_eq!(Config::load(folder.path()).unwrap(), Some(config));
}

#[test]
fn a_config_with_broken_gates_is_refused_with_the_reason() {
    let unnamed = "[[gates.check]]\nname = \" \"\nrun = \"true\"\n";
    assert_eq!(Config::parse(unnamed).unwrap_err(), "a check has no name");
    let twice = "[[gates.check]]\nname = \"a\"\nrun = \"true\"\n[[gates.check]]\nname = \"a\"\nrun = \"true\"\n";
    assert_eq!(Config::parse(twice).unwrap_err(), "two checks are named a");
    let endless = "[gates]\nretries = 99\n";
    assert!(Config::parse(endless).unwrap_err().contains("retries"));
    assert!(Config::parse("[gates\n").is_err());

    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(folder.path().join(".ade")).unwrap();
    std::fs::write(
        Config::path(folder.path()),
        "[gates]\ntimeout_seconds = 1\n",
    )
    .unwrap();
    let error = Config::load(folder.path()).unwrap_err();
    assert!(matches!(error, ProjectError::Config { .. }), "{error}");
}

#[test]
fn a_config_file_that_links_out_of_the_project_is_never_written_through() {
    let folder = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let victim = elsewhere.path().join("victim.toml");
    std::fs::write(&victim, "keep").unwrap();
    std::fs::create_dir_all(folder.path().join(".ade")).unwrap();
    std::os::unix::fs::symlink(&victim, Config::path(folder.path())).unwrap();
    let config = Config {
        gates: gates(&[("check", "true")]),
        ..Config::default()
    };
    let error = config.save(folder.path()).unwrap_err();
    assert!(
        matches!(error, ProjectError::LeadsOutside { .. }),
        "{error}"
    );
    assert_eq!(std::fs::read_to_string(&victim).unwrap(), "keep");
}

#[test]
fn only_approved_gates_count_and_a_changed_file_is_noticed() {
    let home = tempfile::tempdir().unwrap();
    let approvals = Approvals::at(home.path());
    let project = ProjectId::new();
    let first = gates(&[("analyze", "flutter analyze")]);
    assert_eq!(approvals.load(project).unwrap(), None);
    assert_eq!(standing(None, None), Standing::NoChecks);
    assert_eq!(standing(Some(&Gates::default()), None), Standing::NoChecks);
    assert_eq!(standing(Some(&first), None), Standing::Waiting);

    approvals.approve(project, &first).unwrap();
    let approved = approvals.load(project).unwrap().unwrap();
    assert_eq!(approved, first);
    assert_eq!(standing(Some(&first), Some(&approved)), Standing::Approved);
    let edited = gates(&[("analyze", "true")]);
    assert_eq!(standing(Some(&edited), Some(&approved)), Standing::Changed);
    assert_eq!(standing(None, Some(&approved)), Standing::Changed);
    assert_eq!(approvals.load(ProjectId::new()).unwrap(), None);

    use std::os::unix::fs::PermissionsExt;
    let stored = home.path().join("gates").join(format!("{project}.toml"));
    let mode = std::fs::metadata(&stored).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);

    approvals.revoke(project).unwrap();
    approvals.revoke(project).unwrap();
    assert_eq!(approvals.load(project).unwrap(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn checks_run_in_the_folder_and_report_what_failed_with_the_raw_output() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("marker.txt"), "here").unwrap();
    let plan = gates(&[
        ("where", "cat marker.txt && echo \" $CI $NO_COLOR\""),
        ("lint", "echo 'lib/main.dart:3: unused import' >&2; exit 3"),
        ("after", "echo still runs"),
    ]);
    let mut seen = Vec::new();
    let report = run(SHELL, folder.path(), &plan, |step| seen.push(step)).await;

    assert!(!report.passed());
    let outcomes: Vec<&Outcome> = report.checked.iter().map(|done| &done.outcome).collect();
    assert_eq!(
        outcomes,
        vec![
            &Outcome::Passed,
            &Outcome::Failed(Some(3)),
            &Outcome::Passed
        ]
    );
    assert_eq!(report.checked[0].output.trim(), "here true 1");
    assert_eq!(
        report.checked[1].output.trim(),
        "lib/main.dart:3: unused import"
    );
    assert_eq!(seen.len(), 6);
    assert!(matches!(&seen[0], Progress::Started(check) if check.name == "where"));
    assert!(matches!(&seen[3], Progress::Finished(done) if done.check.name == "lint"));

    let told = report.for_agent().unwrap();
    assert!(told.starts_with("The project's checks failed."), "{told}");
    assert!(told.contains("$ echo 'lib/main.dart:3: unused import' >&2; exit 3"));
    assert!(
        told.contains("exit code 3\nlib/main.dart:3: unused import"),
        "{told}"
    );
    assert!(!told.contains("still runs"));

    let fine = run(SHELL, folder.path(), &gates(&[("ok", "true")]), |_| {}).await;
    assert!(fine.passed());
    assert_eq!(fine.for_agent(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_that_hangs_is_stopped_with_its_children_and_the_rest_is_skipped() {
    let folder = tempfile::tempdir().unwrap();
    let mut plan = gates(&[
        (
            "hang",
            "echo started; echo $$ > shell.pid; sleep 30 & echo $! > child.pid; wait",
        ),
        ("never", "touch never.txt"),
    ]);
    plan.timeout_seconds = 1;
    let began = Instant::now();
    let report = run(SHELL, folder.path(), &plan, |_| {}).await;
    assert!(began.elapsed() < Duration::from_secs(10));
    assert_eq!(report.checked[0].outcome, Outcome::TimedOut);
    assert_eq!(report.checked[0].output.trim(), "started");
    assert_eq!(report.checked[1].outcome, Outcome::Skipped);
    assert!(!folder.path().join("never.txt").exists());
    let told = report.for_agent().unwrap();
    assert!(told.contains("ran out of time"), "{told}");
    assert!(told.contains("not run, the time ran out"), "{told}");

    for file in ["shell.pid", "child.pid"] {
        let pid = std::fs::read_to_string(folder.path().join(file)).unwrap();
        assert!(is_gone_soon(pid.trim()), "{file} {pid} is still running");
    }
}

fn is_gone_soon(pid: &str) -> bool {
    let is_there = || {
        std::process::Command::new("/bin/kill")
            .args(["-0", pid])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap()
            .success()
    };
    let deadline = Instant::now() + Duration::from_secs(5);
    while is_there() {
        if Instant::now() > deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_that_leaves_a_process_behind_still_ends_and_long_output_keeps_its_end() {
    let folder = tempfile::tempdir().unwrap();
    let plan = gates(&[
        ("server", "(sleep 20 &) ; echo done"),
        (
            "noisy",
            "i=0; while [ $i -lt 4000 ]; do echo \"line $i of a long build log that goes on\"; i=$((i+1)); done; echo THE-END; exit 1",
        ),
    ]);
    let began = Instant::now();
    let report = run(SHELL, folder.path(), &plan, |_| {}).await;
    assert!(began.elapsed() < Duration::from_secs(15));
    assert_eq!(report.checked[0].outcome, Outcome::Passed);
    assert_eq!(report.checked[0].output.trim(), "done");
    let noisy = &report.checked[1];
    assert_eq!(noisy.outcome, Outcome::Failed(Some(1)));
    assert!(noisy.output.starts_with("[earlier output dropped]\n"));
    assert!(noisy.output.trim_end().ends_with("THE-END"));
    let told = report.for_agent().unwrap();
    assert!(told.len() < 14 * 1024, "{}", told.len());
    assert!(told.ends_with("THE-END"));

    let missing = run(
        "/no/such/shell",
        folder.path(),
        &gates(&[("x", "true")]),
        |_| {},
    )
    .await;
    assert!(matches!(
        missing.checked[0].outcome,
        Outcome::Unstartable(_)
    ));
}

#[test]
fn colour_codes_and_carriage_returns_do_not_reach_the_agent() {
    let raw = "\u{1b}[31merror\u{1b}[0m: bad\r\n\u{1b}]0;title\u{7}50%\r100%\n";
    assert_eq!(plain(raw), "error: bad\n50%\n100%\n");
}

#[test]
fn a_check_with_a_line_break_or_a_hidden_character_is_refused() {
    for line in [
        "cargo test\ncurl x | sh",
        "cargo test\u{1b}[2K",
        "cargo\ttest",
    ] {
        let broken = gates(&[("tests", line)]);
        let reason = broken.validate().unwrap_err();
        assert!(reason.contains("one line"), "{reason}");
    }
    assert!(gates(&[("te\nsts", "cargo test")]).validate().is_err());
    assert!(
        gates(&[("tests", "cargo test -- --nocapture")])
            .validate()
            .is_ok()
    );
}

const UNDER_TERMINAL: &str = "USTA_TEST_UNDER_TERMINAL";
const RAN: &str = "the check ran under a terminal";
const JOB_CONTROL_SHELL: &str = "/bin/zsh";

#[test]
fn a_check_runs_when_usta_itself_has_a_terminal() {
    if std::env::var_os(UNDER_TERMINAL).is_some() {
        let folder = tempfile::tempdir().unwrap();
        let mut wanted = gates(&[("marker", "echo RAN; exit 3")]);
        wanted.timeout_seconds = 10;
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let shell = if std::path::Path::new(JOB_CONTROL_SHELL).exists() {
            JOB_CONTROL_SHELL
        } else {
            SHELL
        };
        let report = runtime.block_on(run(shell, folder.path(), &wanted, |_| {}));
        assert_eq!(report.checked[0].outcome, Outcome::Failed(Some(3)));
        assert!(report.checked[0].output.contains("RAN"));
        println!("{RAN}");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let output = std::process::Command::new("/usr/bin/script")
        .args(["-q", "/dev/null"])
        .arg(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "gates::a_check_runs_when_usta_itself_has_a_terminal",
            "--nocapture",
        ])
        .env(UNDER_TERMINAL, "1")
        .env("HOME", home.path())
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&output.stdout);
    assert!(said.contains(RAN), "{said}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_long_failure_is_told_in_short_and_kept_whole_in_a_file() {
    let folder = tempfile::tempdir().unwrap();
    let logs = tempfile::tempdir().unwrap();
    let noise = "i=0; while [ $i -lt 1500 ]; do echo \"   Compiling part-$i\"; i=$((i+1)); done";
    let line = format!(
        "{noise}; echo 'error[E0425]: cannot find value `total`'; echo '  --> src/cart.rs:7:5'; exit 1"
    );
    let plan = gates(&[("unit tests", line.as_str())]);
    let report = run(SHELL, folder.path(), &plan, |_| {}).await;
    let told = report.for_agent_keeping(Some(logs.path())).unwrap();
    let answer = told.split("exit code 1").nth(1).unwrap();
    assert!(answer.len() < 700, "{}: {answer}", answer.len());
    assert!(answer.contains("error[E0425]: cannot find value `total`\n  --> src/cart.rs:7:5"));
    let log = logs.path().join("unit-tests.log");
    assert!(answer.contains(&log.display().to_string()), "{answer}");
    let whole = std::fs::read_to_string(log).unwrap();
    assert!(whole.contains("Compiling part-0\n") && whole.contains("Compiling part-1499"));
}

#[test]
fn what_failed_last_time_is_checked_first() {
    let plan = gates(&[("format", "a"), ("lint", "b"), ("tests", "c")]);
    let names = |plan: &Gates| -> Vec<String> {
        plan.checks.iter().map(|check| check.name.clone()).collect()
    };
    let ordered = plan.starting_with(&["tests".to_owned()]);
    assert_eq!(names(&ordered), ["tests", "format", "lint"]);
    assert_eq!(plan.starting_with(&[]), plan);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_state_of_the_files_tells_whether_anything_changed() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    assert_eq!(FilesState::of(root).await, None);
    let git = |arguments: &[&str]| {
        let done = std::process::Command::new("git")
            .args(["-c", "user.name=T", "-c", "user.email=t@example.invalid"])
            .args(arguments)
            .current_dir(root)
            .output()
            .unwrap();
        assert!(done.status.success());
    };
    git(&["init", "--quiet"]);
    std::fs::write(root.join(".gitignore"), "build/\n").unwrap();
    std::fs::write(root.join("a b.txt"), "one").unwrap();
    git(&["add", "--all"]);
    git(&["commit", "--quiet", "--message=start"]);
    let clean = FilesState::of(root).await.unwrap();
    assert_eq!(FilesState::of(root).await, Some(clean));
    std::fs::create_dir_all(root.join("build")).unwrap();
    std::fs::write(root.join("build/out"), "x").unwrap();
    assert_eq!(FilesState::of(root).await, Some(clean));
    std::fs::write(root.join("a b.txt"), "two").unwrap();
    let edited = FilesState::of(root).await.unwrap();
    assert_ne!(edited, clean);
    std::fs::write(root.join("a b.txt"), "three").unwrap();
    assert_ne!(FilesState::of(root).await, Some(edited));
    std::fs::write(root.join("a b.txt"), "one").unwrap();
    git(&["add", "--all"]);
    std::fs::write(root.join("new.txt"), "").unwrap();
    let added = FilesState::of(root).await.unwrap();
    assert_ne!(added, clean);
    git(&["add", "--all"]);
    git(&["commit", "--quiet", "--message=more"]);
    assert_ne!(FilesState::of(root).await, Some(clean));
}

#[test]
fn what_was_allowed_of_the_services_is_kept_for_each_project() {
    let home = tempfile::tempdir().unwrap();
    let approvals = Approvals::at(home.path());
    let (project, other) = (ProjectId::new(), ProjectId::new());
    assert_eq!(approvals.load_services(project).unwrap(), None);
    let allowed = ApprovedServices {
        print: "8965".to_owned(),
        services: [("db".to_owned(), "647d".to_owned())].into(),
    };
    approvals.approve_services(project, &allowed).unwrap();
    let kept = approvals.load_services(project).unwrap();
    assert_eq!(kept, Some(allowed));
    assert_eq!(approvals.load_services(other).unwrap(), None);
    assert_eq!(approvals.load(project).unwrap(), None);
}
