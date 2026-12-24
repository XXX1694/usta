use std::fs;
use std::path::{Path, PathBuf};

const BINARIES: [&str; 4] = ["all", "ios_stream_live", "live", "perf"];
const LIVE: &str = "_live";

fn inside(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<_> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .map(|entry| entry.unwrap().path())
        .collect();
    found.sort();
    found
}

fn name(path: &Path) -> String {
    path.file_stem().unwrap().to_string_lossy().into_owned()
}

fn is_rust(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "rs")
}

fn forgotten_in(folder: &Path, root: &str) -> Vec<PathBuf> {
    let root = folder.join(root);
    let declared = fs::read_to_string(&root).unwrap();
    inside(folder)
        .into_iter()
        .filter(|path| *path != root && (is_rust(path) || path.is_dir()))
        .flat_map(|path| {
            let line = format!("mod {};", name(&path));
            if path.is_dir() && !path.join("mod.rs").exists() {
                inside(&path)
                    .into_iter()
                    .filter(|path| is_rust(path))
                    .collect()
            } else if !declared.lines().any(|said| said.ends_with(&line)) {
                vec![path]
            } else if path.is_dir() {
                forgotten_in(&path, "mod.rs")
            } else {
                Vec::new()
            }
        })
        .collect()
}

#[test]
fn every_file_of_tests_is_in_the_one_binary_of_its_crate() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut gathered = 0;
    for tests in inside(&crates).iter().map(|of| of.join("tests")) {
        for path in inside(&tests) {
            let shown = path.display();
            if is_rust(&path) {
                assert!(name(&path).ends_with(LIVE), "{shown} is one more binary");
            } else if path.join("main.rs").exists() {
                let known = BINARIES.contains(&name(&path).as_str());
                assert!(known, "{shown} is one more binary");
                let forgotten = forgotten_in(&path, "main.rs");
                assert!(forgotten.is_empty(), "never run: {forgotten:?}");
                gathered += 1;
            }
        }
    }
    assert!(gathered >= 13, "only {gathered} binaries were found");
}
