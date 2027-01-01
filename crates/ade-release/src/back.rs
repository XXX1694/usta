use std::fs;
use std::path::{Path, PathBuf};

use crate::fault::{Elsewhere, Fault};
use crate::note::notes;

const CAME_BACK: &str = "came-back";
const TOOL: &str = "exchange";
pub(crate) const QUIT: &str = "quit";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Back {
    DidNotStart,
    Refused(Fault),
}

impl Back {
    pub fn speaks_against_the_version(&self) -> bool {
        match self {
            Self::DidNotStart => true,
            Self::Refused(fault) => {
                !matches!(fault, Fault::Taken { .. } | Fault::Tool { tool: QUIT })
            }
        }
    }

    pub(crate) fn tells(&self, room: &Path) {
        let words = match self {
            Self::DidNotStart => String::new(),
            Self::Refused(fault) => {
                let folder = fault.folder().unwrap_or(Path::new(""));
                format!("{}\n{}", fault.kind(), folder.display())
            }
        };
        notes(room, CAME_BACK, &words).ok();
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
            Fault::Tool { tool: QUIT },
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
            Back::Refused(Fault::Tool { tool: QUIT }),
        ] {
            back.tells(room.path());
            assert_eq!(came_back(room.path()), Some(back));
            assert_eq!(came_back(room.path()), None, "told once");
        }
        Back::Refused(Fault::Damaged).tells(room.path());
        let other = Back::Refused(Fault::Tool { tool: TOOL });
        assert_eq!(came_back(room.path()), Some(other));
    }

    #[test]
    fn what_only_stood_in_the_way_says_nothing_against_the_version() {
        let folder = PathBuf::from("/Applications");
        for (back, speaks) in [
            (Back::DidNotStart, true),
            (Back::Refused(Fault::WrongSignature), true),
            (Back::Refused(Fault::Tool { tool: TOOL }), true),
            (Back::Refused(Fault::Tool { tool: QUIT }), false),
            (Back::Refused(Fault::Taken { folder }), false),
        ] {
            assert_eq!(back.speaks_against_the_version(), speaks, "{back:?}");
        }
    }
}
