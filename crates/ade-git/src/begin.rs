use std::fs;
use std::path::Path;

use crate::error::GitError;
use crate::repo;
use crate::run::Git;

const LEFT_OUT: [&str; 14] = [
    ".DS_Store",
    ".env",
    ".env.*",
    "!.env.example",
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
    Git::at(root).run(&["init", "--quiet", "--initial-branch=main"])?;
    if root.join(".gitignore").exists() {
        return Ok(());
    }
    let info = repo::common_dir(&repo::open(root)?)?.join("info");
    fs::create_dir_all(&info)?;
    let exclude = info.join("exclude");
    let mut text = fs::read_to_string(&exclude).unwrap_or_default();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    for pattern in LEFT_OUT {
        text.push_str(pattern);
        text.push('\n');
    }
    fs::write(&exclude, text)?;
    Ok(())
}

pub fn introduce(root: &Path, name: &str, email: &str) -> Result<(), GitError> {
    let git = Git::at(root);
    git.run(&["config", "--global", "user.name", name.trim()])?;
    git.run(&["config", "--global", "user.email", email.trim()])?;
    Ok(())
}
