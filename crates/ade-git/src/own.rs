use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FOLDER: &str = "usta";
const HELD_BY_GIT: &str = ".lock";
const A_LOOK: (&str, &str) = ("looked-", ".index");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Own {
    Points,
    AloneAtThePoints,
    ThrownAway,
    HooksOfAMerge,
    GateOfAMerge,
    NewOnTheWayBack,
    OutsideOnTheWayBack,
    BroughtOnTheWayBack,
    MarkOfTheWayBack,
    BridgeOfTheWayBack,
}

impl Own {
    const ALL: [Self; 10] = [
        Self::Points,
        Self::AloneAtThePoints,
        Self::ThrownAway,
        Self::HooksOfAMerge,
        Self::GateOfAMerge,
        Self::NewOnTheWayBack,
        Self::OutsideOnTheWayBack,
        Self::BroughtOnTheWayBack,
        Self::MarkOfTheWayBack,
        Self::BridgeOfTheWayBack,
    ];

    const fn name(self) -> &'static str {
        match self {
            Self::Points => "checkpoints",
            Self::AloneAtThePoints => "checkpoints.lock",
            Self::ThrownAway => "reverted",
            Self::HooksOfAMerge => "hooks",
            Self::GateOfAMerge => "gate",
            Self::NewOnTheWayBack => "back.new",
            Self::OutsideOnTheWayBack => "back.outside",
            Self::BroughtOnTheWayBack => "back.brought",
            Self::MarkOfTheWayBack => "back.mark",
            Self::BridgeOfTheWayBack => "bridge.index",
        }
    }

    const fn is_a_folder(self) -> bool {
        matches!(
            self,
            Self::Points | Self::ThrownAway | Self::HooksOfAMerge | Self::GateOfAMerge
        )
    }

    pub(crate) fn within(self, git_dir: &Path) -> PathBuf {
        folder_in(git_dir).join(self.name())
    }
}

pub(crate) fn folder_in(git_dir: &Path) -> PathBuf {
    git_dir.join(FOLDER)
}

pub(crate) fn a_look_at_the_index(git_dir: &Path, process: u32, look: u32) -> PathBuf {
    let (begins, ends) = A_LOOK;
    folder_in(git_dir).join(format!("{begins}{process}-{look}{ends}"))
}

pub(crate) fn stranger_in(git_dir: &Path) -> io::Result<Option<PathBuf>> {
    for entry in fs::read_dir(folder_in(git_dir))? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if !is_ours(&entry.file_name(), kind.is_dir(), kind.is_file()) {
            return Ok(Some(entry.path()));
        }
    }
    Ok(None)
}

fn is_ours(name: &OsStr, is_a_folder: bool, is_a_file: bool) -> bool {
    let Some(name) = name.to_str() else {
        return false;
    };
    if let Some(known) = Own::ALL.into_iter().find(|known| known.name() == name) {
        return match known.is_a_folder() {
            true => is_a_folder,
            false => is_a_file,
        };
    }
    let index = name.strip_suffix(HELD_BY_GIT).unwrap_or(name);
    let is_a_look = index
        .strip_prefix(A_LOOK.0)
        .and_then(|rest| rest.strip_suffix(A_LOOK.1))
        .is_some_and(is_a_count);
    is_a_file && (is_a_look || index == Own::BridgeOfTheWayBack.name())
}

fn is_a_count(number: &str) -> bool {
    let counts = |sign: char| sign.is_ascii_digit() || sign == '-';
    !number.is_empty() && number.chars().all(counts)
}

#[cfg(test)]
mod tests;
