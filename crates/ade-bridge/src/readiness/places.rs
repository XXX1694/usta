use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const PROGRAM: &str = "claude";
const OF_THE_PERSON: [&str; 8] = [
    ".local/bin",
    ".claude/local",
    ".npm-global/bin",
    ".volta/bin",
    ".bun/bin",
    "Library/pnpm",
    ".asdf/shims",
    ".local/share/mise/shims",
];
const OF_THE_MAC: [&str; 2] = ["/opt/homebrew/bin", "/usr/local/bin"];
const NODE_VERSIONS: [(&str, &str); 2] = [
    (".nvm/versions/node", "bin"),
    (".local/share/fnm/node-versions", "installation/bin"),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places {
    folders: Vec<PathBuf>,
    versions: Vec<(PathBuf, PathBuf)>,
}

impl Places {
    pub fn usual(home: &Path) -> Self {
        let mut places = Self::of_the_person(home);
        places.folders.extend(OF_THE_MAC.map(PathBuf::from));
        places
    }

    pub fn of_the_person(home: &Path) -> Self {
        Self {
            folders: OF_THE_PERSON.iter().map(|own| home.join(own)).collect(),
            versions: NODE_VERSIONS
                .iter()
                .map(|(versions, bin)| (home.join(versions), PathBuf::from(bin)))
                .collect(),
        }
    }

    pub fn find(&self) -> Option<PathBuf> {
        let kept = self.folders.iter().cloned();
        let by_version = self
            .versions
            .iter()
            .flat_map(|(versions, bin)| newest_first(versions, bin));
        kept.chain(by_version)
            .map(|folder| folder.join(PROGRAM))
            .find(|program| runs(program))
    }
}

fn newest_first(versions: &Path, bin: &Path) -> Vec<PathBuf> {
    let mut found: Vec<(Vec<u32>, PathBuf)> = fs::read_dir(versions)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let numbers = name
                .split(|part: char| !part.is_ascii_digit())
                .filter_map(|part| part.parse().ok())
                .collect();
            (numbers, entry.path().join(bin))
        })
        .collect();
    found.sort_by(|one, other| other.cmp(one));
    found.into_iter().map(|(_, folder)| folder).collect()
}

fn runs(program: &Path) -> bool {
    fs::metadata(program)
        .is_ok_and(|known| known.is_file() && known.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(folder: PathBuf, mode: u32) -> PathBuf {
        fs::create_dir_all(&folder).unwrap();
        let program = folder.join(PROGRAM);
        fs::write(&program, "#!/bin/sh\n").unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(mode)).unwrap();
        program
    }

    #[test]
    fn a_home_without_claude_has_none() {
        let home = tempfile::tempdir().unwrap();
        assert_eq!(Places::of_the_person(home.path()).find(), None);
        assert_eq!(Places::default().find(), None);
    }

    #[test]
    fn the_place_of_the_installer_comes_first() {
        let home = tempfile::tempdir().unwrap();
        let old = put(home.path().join(".claude/local"), 0o755);
        let places = Places::of_the_person(home.path());
        assert_eq!(places.find(), Some(old));
        let native = put(home.path().join(".local/bin"), 0o755);
        assert_eq!(places.find(), Some(native));
    }

    #[test]
    fn a_file_that_cannot_run_and_a_broken_link_do_not_count() {
        let home = tempfile::tempdir().unwrap();
        put(home.path().join(".local/bin"), 0o644);
        let volta = home.path().join(".volta/bin");
        fs::create_dir_all(&volta).unwrap();
        std::os::unix::fs::symlink(home.path().join("gone"), volta.join(PROGRAM)).unwrap();
        assert_eq!(Places::of_the_person(home.path()).find(), None);
    }

    #[test]
    fn the_newest_node_is_asked_first() {
        let home = tempfile::tempdir().unwrap();
        let versions = home.path().join(".nvm/versions/node");
        put(versions.join("v9.11.2/bin"), 0o755);
        let newest = put(versions.join("v22.4.0/bin"), 0o755);
        put(versions.join("v20.19.1/bin"), 0o755);
        assert_eq!(Places::of_the_person(home.path()).find(), Some(newest));
    }

    #[test]
    fn the_usual_places_are_those_of_the_person_and_of_the_mac() {
        let places = Places::usual(Path::new("/Users/someone"));
        assert_eq!(
            places.folders.first(),
            Some(&PathBuf::from("/Users/someone/.local/bin"))
        );
        assert!(places.folders.ends_with(&OF_THE_MAC.map(PathBuf::from)));
        assert_eq!(places.versions.len(), NODE_VERSIONS.len());
    }
}
