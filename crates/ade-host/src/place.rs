use std::io;
use std::path::{Path, PathBuf};

use crate::files::own_folder;

const FOLDER: &str = "host";
const SOCKET: &str = "host.sock";
const LOCK: &str = "host.lock";
const RAISER: &str = "raiser.lock";
const BRIDGE: &str = "hook.sock";
const LOG: &str = "host.log";
const OUTFIT: &str = "queue.json";
const LONGEST: usize = 103;
const SEED: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0000_0100_0000_01b3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub data: PathBuf,
    pub folder: PathBuf,
    pub socket: PathBuf,
    pub store: Option<PathBuf>,
    pub journal: Option<PathBuf>,
}

impl Place {
    pub fn of(data: &Path) -> Self {
        Self::beside(data, &std::env::temp_dir())
    }

    fn beside(data: &Path, short: &Path) -> Self {
        let folder = data.join(FOLDER);
        let near = folder.join(SOCKET);
        let socket = match near.as_os_str().len() <= LONGEST {
            true => near,
            false => short
                .join(format!("usta-{:016x}", mixed(data)))
                .join(SOCKET),
        };
        Self {
            data: data.to_owned(),
            folder,
            socket,
            store: None,
            journal: None,
        }
    }

    pub fn noting_in(self, journal: &Path) -> Self {
        Self {
            journal: Some(journal.to_owned()),
            ..self
        }
    }

    pub fn keeping(self, store: &Path) -> Self {
        Self {
            store: Some(store.to_owned()),
            ..self
        }
    }

    pub fn bridge(&self) -> PathBuf {
        self.socket.with_file_name(BRIDGE)
    }

    pub(crate) fn lock(&self) -> PathBuf {
        self.folder.join(LOCK)
    }

    pub(crate) fn raiser(&self) -> PathBuf {
        self.folder.join(RAISER)
    }

    pub(crate) fn outfit(&self) -> PathBuf {
        self.folder.join(OUTFIT)
    }

    pub(crate) fn log(&self) -> PathBuf {
        self.folder.join(LOG)
    }

    pub(crate) fn is_made(&self) -> io::Result<()> {
        let beside = self.socket.parent().unwrap_or(&self.folder);
        own_folder(&self.folder)?;
        own_folder(beside)?;
        Ok(())
    }
}

fn mixed(data: &Path) -> u64 {
    let bytes = data.as_os_str().as_encoded_bytes();
    bytes.iter().fold(SEED, |mixed, byte| {
        (mixed ^ u64::from(*byte)).wrapping_mul(PRIME)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_path_gets_a_short_socket_of_its_own() {
        let short = Path::new("/tmp");
        let usual = Place::beside(Path::new("/Users/dev/Library/Usta"), short);
        assert_eq!(usual.socket, usual.folder.join(SOCKET));
        let far = |name: &str| Place::beside(&PathBuf::from("/Users/dev").join(name), short);
        let (one, two) = (far(&"a".repeat(120)), far(&"b".repeat(120)));
        assert!(one.socket.as_os_str().len() <= LONGEST);
        assert_ne!(one.socket, two.socket);
        assert_eq!(one, far(&"a".repeat(120)));
    }
}
