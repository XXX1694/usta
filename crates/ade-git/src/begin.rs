use std::fs;
use std::path::Path;

use crate::error::GitError;
use crate::repo;
use crate::run::Git;

const SECRETS: [&str; 3] = [".env", ".env.*", "!.env.example"];
const BUILD_OUTPUT: [&str; 11] = [
    ".DS_Store",
    "node_modules/",
    "target/",
    "build/",
    "dist/",
    ".next/",
    "Pods/",
    "DerivedData/",
    ".venv/",
    "venv/",
    "__pycache__/",
];

pub fn begin(root: &Path) -> Result<(), GitError> {
    if repo::open(root).is_ok() {
        return Ok(());
    }
    Git::at(root).run(&["init", "--quiet", "--initial-branch=main"])?;
    let mut left_out = SECRETS.to_vec();
    if !root.join(".gitignore").exists() {
        left_out.extend(BUILD_OUTPUT);
    }
    let info = repo::common_dir(&repo::open(root)?)?.join("info");
    fs::create_dir_all(&info)?;
    let exclude = info.join("exclude");
    let mut text = fs::read_to_string(&exclude).unwrap_or_default();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    for pattern in left_out {
        text.push_str(pattern);
        text.push('\n');
    }
    fs::write(&exclude, text)?;
    Ok(())
}

pub fn introduce(root: &Path, name: &str, email: &str) -> Result<(), GitError> {
    let git = Git::at(root);
    let scope = match introduces_everywhere(root) {
        true => "--global",
        false => "--local",
    };
    git.run(&["config", scope, "user.name", name.trim()])?;
    git.run(&["config", scope, "user.email", email.trim()])?;
    Ok(())
}

pub fn introduces_everywhere(root: &Path) -> bool {
    let asked = ["config", "--type=bool", "--get", "user.useConfigOnly"];
    let forbids_a_default = Git::at(root)
        .output(&asked)
        .is_ok_and(|answer| answer.stdout.trim_ascii() == b"true");
    !forbids_a_default
}
