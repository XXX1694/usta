use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use ade_files::{
    Create, Drafts, Form, Found, Kept, Opened, Refused, Save, Saved, Stamp, create, open, save,
};
use tempfile::TempDir;

mod dice;
mod look;

pub use dice::Dice;
pub use look::Look;

pub struct Room {
    all: TempDir,
}

impl Room {
    pub fn new() -> Self {
        let all = tempfile::Builder::new()
            .prefix("usta файлы ")
            .tempdir()
            .unwrap();
        fs::create_dir(all.path().join("project")).unwrap();
        fs::create_dir(all.path().join("elsewhere")).unwrap();
        Self { all }
    }

    pub fn project(&self) -> PathBuf {
        self.all.path().join("project")
    }

    pub fn elsewhere(&self) -> PathBuf {
        self.all.path().join("elsewhere")
    }

    pub fn data(&self) -> PathBuf {
        self.all.path().join("data")
    }

    pub fn kept(&self) -> Kept {
        Kept::new(self.data().join("kept"), is_secret)
    }

    pub fn drafts(&self) -> Drafts {
        Drafts::new(self.data().join("drafts"), is_secret)
    }

    pub fn file(&self, name: &str, bytes: impl AsRef<[u8]>) -> PathBuf {
        let path = self.project().join(name);
        fs::write(&path, bytes).unwrap();
        path
    }

    pub fn names(&self) -> Vec<String> {
        names(&self.project())
    }
}

pub fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

pub fn is_secret(path: &Path) -> bool {
    path.extension().is_some_and(|end| end == "env") || path.file_name() == Some(".env".as_ref())
}

pub fn opened(path: &Path) -> Opened {
    match open(path).unwrap() {
        Found::Text(opened) => opened,
        other => panic!("{} is not text: {other:?}", path.display()),
    }
}

pub fn put(path: &Path, before: &Opened, text: &str, kept: &Kept) -> Result<Saved, Refused> {
    let ask = Save {
        path,
        text,
        form: &before.form,
        over: &before.stamp,
        in_place: false,
    };
    save(&ask, kept)
}

pub fn make(path: &Path, text: &str, like: Option<&Opened>, kept: &Kept) -> Result<Stamp, Refused> {
    let ask = Create {
        path,
        text,
        form: &like.map_or_else(Form::default, |like| like.form),
        like: like.map(|like| &like.stamp),
    };
    create(&ask, kept)
}

pub fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
}

pub fn run(program: &str, args: &[&str], path: &Path) -> String {
    let output = Command::new(program).args(args).arg(path).output().unwrap();
    let told = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{program} {args:?}: {told}");
    String::from_utf8_lossy(&output.stdout).into_owned()
}
