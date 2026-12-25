use ade_git::to_commit;

use crate::support::Repo;

#[test]
fn what_goes_into_a_commit_is_told_without_the_secret_files() {
    let repo = Repo::new();
    repo.write("src/cart.ts", "one\n");
    repo.write(".env.shared", "TOKEN=before\n");
    repo.commit_all("files");
    let root = repo.path("");
    assert_eq!(to_commit(&root).unwrap(), Default::default());
    repo.write("src/cart.ts", "two\n");
    repo.write(".env.shared", "TOKEN=very-private-word\n");
    repo.write("src/total.ts", "new\n");
    repo.write(".env", "TOKEN=another-private-word\n");
    let told = to_commit(&root).unwrap();
    assert!(told.files.contains("new file: src/total.ts"));
    assert!(told.files.contains("src/cart.ts") && told.diff.contains("+two"));
    let whole = format!("{}{}", told.files, told.diff);
    assert!(!whole.contains(".env") && !whole.contains("private-word"));
}
