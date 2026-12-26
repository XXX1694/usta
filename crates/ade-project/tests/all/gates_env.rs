use ade_project::gates::run;
use ade_project::{Check, Gates};

#[tokio::test]
async fn a_check_reads_the_addresses_of_its_worktree_and_not_those_of_the_shell() {
    let folder = tempfile::tempdir().unwrap();
    let own = "postgres://app:x@localhost/harbor_dev_copy_3".to_owned();
    let env = [("DATABASE_URL".to_owned(), own.clone())];
    let plan = Gates::of([Check::new("base", "echo \"$DATABASE_URL\"")]);
    let report = run("/bin/sh", folder.path(), &env, &plan, |_| {}).await;
    assert_eq!(report.checked[0].output.trim(), own);
    let report = run("/bin/sh", folder.path(), &[], &plan, |_| {}).await;
    assert_eq!(report.checked[0].output.trim(), "");
}
