use std::path::{Path, PathBuf};

use serde_json::Value;

const TURNED_OFF: &str = "disableRemoteControl";
const EVERY_SESSION: &str = "remoteControlAtStartup";
const FOLDER: &str = "CLAUDE_CONFIG_DIR";
const OF_A_PROJECT: [&str; 2] = [".claude/settings.local.json", ".claude/settings.json"];
const OF_THE_PERSON: &str = "settings.json";

fn says(file: &Path, key: &str) -> bool {
    let told = std::fs::read(file).ok();
    let told = told.and_then(|told| serde_json::from_slice::<Value>(&told).ok());
    told.is_some_and(|settings| settings[key] == true)
}

pub fn own_folder() -> PathBuf {
    let folder = std::env::var_os(FOLDER).filter(|folder| !folder.is_empty());
    let own = || std::env::home_dir().unwrap_or_default().join(".claude");
    folder.map_or_else(own, PathBuf::from)
}

pub fn sends_every_session(own: &Path) -> bool {
    says(&own.join(OF_THE_PERSON), EVERY_SESSION)
}

pub fn turned_off_in(project: &Path, own: &Path) -> Option<PathBuf> {
    let files = OF_A_PROJECT.iter().map(|file| project.join(file));
    let mut files = files.chain([own.join(OF_THE_PERSON)]);
    files.find(|file| says(file, TURNED_OFF))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_that_turns_the_phone_off_is_named() {
        let (project, own) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let writes = |file: PathBuf, text: &str| {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        };
        let found = || turned_off_in(project.path(), own.path());
        assert_eq!(found(), None);
        writes(
            own.path().join(OF_THE_PERSON),
            "{\"disableRemoteControl\": false}",
        );
        writes(project.path().join(OF_A_PROJECT[1]), "{ not json");
        assert_eq!(found(), None);
        writes(
            own.path().join(OF_THE_PERSON),
            "{\"disableRemoteControl\": true}",
        );
        assert_eq!(found(), Some(own.path().join(OF_THE_PERSON)));
        let nearer = project.path().join(OF_A_PROJECT[0]);
        writes(nearer.clone(), "{\"disableRemoteControl\": true}");
        assert_eq!(found(), Some(nearer));
        assert!(!sends_every_session(own.path()));
        let every = "{\"remoteControlAtStartup\": true}";
        writes(own.path().join(OF_THE_PERSON), every);
        assert!(sends_every_session(own.path()));
    }
}
