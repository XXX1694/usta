use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

const STAND_IN: &str = "#!/bin/sh\n. \"$0.does\"\n";

pub fn known_to_macos(name: &str, text: &str) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    let folder = std::env::temp_dir().join("usta-stand-ins");
    let kept = folder.join(format!("{name}-{:x}", hasher.finish()));
    if !kept.exists() {
        fs::create_dir_all(&folder).unwrap();
        let new = tempfile::NamedTempFile::new_in(&folder).unwrap();
        fs::write(new.path(), text).unwrap();
        fs::set_permissions(new.path(), fs::Permissions::from_mode(0o755)).unwrap();
        new.persist_noclobber(&kept).ok();
        assert!(kept.exists());
    }
    kept
}

pub fn script(path: &Path, does: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut beside = path.as_os_str().to_owned();
    beside.push(".does");
    fs::write(beside, format!("{does}\n")).unwrap();
    if fs::symlink_metadata(path).is_err() {
        symlink(known_to_macos("stand-in", STAND_IN), path).unwrap();
    }
}
