use std::path::{Path, PathBuf};

use crate::recipe::Tongue;

pub fn of(file: &Path, tongue: Tongue, not_above: &Path) -> Option<PathBuf> {
    let folders = file.ancestors().skip(1);
    let mut folders = folders.take_while(|folder| folder.starts_with(not_above));
    let has_a_sign = |folder: &&Path| {
        let mut signs = tongue.signs().iter();
        signs.any(|sign| folder.join(sign).is_file())
    };
    let found = match tongue.takes_the_topmost() {
        true => folders.filter(has_a_sign).last(),
        false => folders.find(has_a_sign),
    };
    found.map(Path::to_owned)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn the_folder_of_a_project_is_the_nearest_with_a_sign_and_the_topmost_of_rust() {
        let room = tempfile::tempdir().unwrap();
        let top = room.path().join("work");
        for sign in [
            "Cargo.toml",
            "crates/one/Cargo.toml",
            "web/package.json",
            "web/app/tsconfig.json",
        ] {
            let sign = top.join(sign);
            fs::create_dir_all(sign.parent().unwrap()).unwrap();
            fs::write(sign, "").unwrap();
        }
        fs::write(room.path().join("Cargo.toml"), "").unwrap();
        let root = |file: &str| {
            let file = top.join(file);
            let found = of(&file, Tongue::of_path(&file)?, &top)?;
            Some(found.strip_prefix(&top).unwrap().display().to_string())
        };
        assert_eq!(root("crates/one/src/lib.rs").as_deref(), Some(""));
        assert_eq!(root("web/app/src/a.ts").as_deref(), Some("web/app"));
        assert_eq!(root("web/b.js").as_deref(), Some("web"));
        assert_eq!(root("tool/a.go"), None, "nothing above the session");
    }
}
