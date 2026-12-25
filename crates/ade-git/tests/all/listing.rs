use ade_git::{files_of, ignored_among};

use crate::support::Repo;

#[test]
fn the_files_of_a_project_are_told_without_the_ignored_ones() {
    let repo = Repo::new();
    repo.write(".gitignore", "made/\n");
    repo.write("src/Цена.ts", "1\n");
    repo.commit_all("files");
    repo.write("src/new.ts", "2\n");
    repo.write("made/out.js", "3\n");
    let root = repo.path("");
    let files = files_of(&root).unwrap();
    for name in [".gitignore", "src/Цена.ts", "src/new.ts"] {
        assert!(files.contains(&name.to_owned()), "{name} in {files:?}");
    }
    assert!(!files.iter().any(|name| name.starts_with("made")));

    let asked = ["made/none.js", "src/none.ts"].map(str::to_owned);
    let ignored = ignored_among(&root, &asked).unwrap();
    assert_eq!(ignored.into_iter().collect::<Vec<_>>(), ["made/none.js"]);
    assert!(ignored_among(&root, &asked[1..]).unwrap().is_empty());
    assert!(ignored_among(&root, &[]).unwrap().is_empty());
}
