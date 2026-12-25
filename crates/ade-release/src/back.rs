use std::fs;
use std::path::{Path, PathBuf};

use crate::fault::{Elsewhere, Fault};

const CAME_BACK: &str = "came-back";
const TOOL: &str = "exchange";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Back {
    DidNotStart,
    Refused(Fault),
}

impl Back {
    pub(crate) fn tells(&self, room: &Path) {
        let words = match self {
            Self::DidNotStart => String::new(),
            Self::Refused(fault) => {
                let folder = fault.folder().unwrap_or(Path::new(""));
                format!("{}\n{}", fault.kind(), folder.display())
            }
        };
        fs::write(room.join(CAME_BACK), words).ok();
    }

    fn read(words: &str) -> Self {
        let (kind, folder) = words.split_once('\n').unwrap_or((words, ""));
        let folder = PathBuf::from(folder);
        let known = [
            Fault::NoRights {
                folder: folder.clone(),
            },
            Fault::Forbidden {
                folder: folder.clone(),
            },
            Fault::Taken { folder },
            Fault::WrongSignature,
            Fault::AnotherVersion,
            Fault::Elsewhere(Elsewhere::NoApp),
            Fault::Elsewhere(Elsewhere::Image),
            Fault::Elsewhere(Elsewhere::Moved),
        ];
        if kind.trim().is_empty() {
            return Self::DidNotStart;
        }
        let known = known.into_iter().find(|fault| fault.kind() == kind);
        Self::Refused(known.unwrap_or(Fault::Tool { tool: TOOL }))
    }
}

pub(crate) fn forget_the_last(room: &Path) {
    fs::remove_file(room.join(CAME_BACK)).ok();
}

pub fn came_back(room: &Path) -> Option<Back> {
    let words = fs::read_to_string(room.join(CAME_BACK)).ok()?;
    forget_the_last(room);
    Some(Back::read(&words))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reason_is_read_as_it_was_written() {
        let room = tempfile::tempdir().unwrap();
        let folder = PathBuf::from("/Applications");
        for back in [
            Back::DidNotStart,
            Back::Refused(Fault::NoRights {
                folder: folder.clone(),
            }),
            Back::Refused(Fault::Forbidden {
                folder: folder.clone(),
            }),
            Back::Refused(Fault::Taken { folder }),
            Back::Refused(Fault::WrongSignature),
            Back::Refused(Fault::AnotherVersion),
            Back::Refused(Fault::Elsewhere(Elsewhere::Moved)),
        ] {
            back.tells(room.path());
            assert_eq!(came_back(room.path()), Some(back));
            assert_eq!(came_back(room.path()), None, "told once");
        }
        Back::Refused(Fault::Damaged).tells(room.path());
        let other = Back::Refused(Fault::Tool { tool: TOOL });
        assert_eq!(came_back(room.path()), Some(other));
    }
}
