use std::path::{Path, PathBuf};

use ade_release::Fault;
use ade_words as say;

use super::hands::Way;
use super::stage::{Stage, Trouble};
use crate::format::home_path;
use crate::quit::Holding;

const MEGABYTE: u64 = 1_000_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    Update,
    Download,
    Cancel,
    Restart,
    Now,
    Retry,
    Show(PathBuf),
    Open(PathBuf),
    Details,
    Allow,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Told {
    pub line: String,
    pub act: Option<Act>,
    pub why: Option<String>,
}

impl Act {
    pub(super) fn label(&self) -> &'static str {
        match self {
            Act::Update => say::update::update(),
            Act::Download => say::update::download(),
            Act::Cancel => say::update::cancel(),
            Act::Restart => say::update::restart(),
            Act::Now => say::update::now(),
            Act::Retry => say::update::retry(),
            Act::Show(_) => say::update::show(),
            Act::Open(_) => say::update::open(),
            Act::Details => say::common::details(),
            Act::Allow => say::update::allow(),
        }
    }

    pub(super) fn is_quiet(&self) -> bool {
        matches!(self, Act::Cancel | Act::Now | Act::Details)
    }
}

fn plain(line: impl Into<String>, act: Option<Act>) -> Told {
    Told {
        line: line.into(),
        act,
        why: None,
    }
}

fn megabytes(bytes: u64) -> String {
    say::units::megabytes(bytes.div_ceil(MEGABYTE))
}

pub(super) fn told(stage: &Stage, way: Way, old: &str, holding: &Holding) -> Told {
    match stage {
        Stage::Out => out(way),
        Stage::Coming(going) if going.is_checking() => plain(say::update::checking(), None),
        Stage::Coming(going) => {
            let line = say::update::downloading(going.percent());
            plain(line, Some(Act::Cancel))
        }
        Stage::Ready(_) => plain(say::update::ready(), Some(Act::Restart)),
        Stage::Leaving(_) => plain(say::update::ready(), None),
        Stage::Waiting(_) => plain(waits_for(holding), Some(Act::Now)),
        Stage::Downloaded(image) => Told {
            why: Some(say::update::why_downloaded().to_owned()),
            ..plain(say::update::downloaded(), Some(Act::Open(image.clone())))
        },
        Stage::Failed(trouble) => {
            let (line, act, why) = failed(trouble);
            let old = say::update::still_works(old);
            Told {
                line,
                act: Some(act),
                why: Some(format!("{why}\n{old}")),
            }
        }
    }
}

fn out(way: Way) -> Told {
    let by_hand = |why: &'static str| Told {
        why: Some(why.to_owned()),
        ..plain(say::update::by_hand(), Some(Act::Download))
    };
    match way {
        Way::Itself => plain(say::update::new_version(), Some(Act::Update)),
        Way::Unsigned => by_hand(say::update::why_by_hand()),
        Way::Elsewhere => by_hand(say::update::why_not_in_applications()),
    }
}

fn waits_for(holding: &Holding) -> String {
    match holding {
        Holding { agents, .. } if *agents > 0 => say::update::after_agents(*agents),
        Holding { terminals, .. } if *terminals > 0 => say::update::after_terminals(*terminals),
        Holding {
            is_unknown: true, ..
        } => say::update::after_the_agents().to_owned(),
        Holding { scenarios, .. } if *scenarios > 0 => say::update::after_the_scenario().to_owned(),
        Holding { git: true, .. } => say::update::after_git().to_owned(),
        Holding { files, .. } if *files > 0 => say::update::after_your_changes().to_owned(),
        Holding { unsaved, .. } if *unsaved > 0 => say::update::after_the_disk().to_owned(),
        Holding { queued, .. } if *queued > 0 => say::update::after_the_queue().to_owned(),
        _ => say::update::ready().to_owned(),
    }
}

pub(super) fn reason(trouble: Trouble) -> String {
    failed(&trouble).2
}

fn failed(trouble: &Trouble) -> (String, Act, String) {
    let said = |line: &str, act: Act, why: &str| (line.to_owned(), act, why.to_owned());
    let fault = match trouble {
        Trouble::Fault(fault) => fault,
        Trouble::DidNotStart => {
            return said(
                say::update::did_not_start(),
                Act::Retry,
                say::update::why_did_not_start(),
            );
        }
    };
    let named = |folder: &Path| home_path(folder);
    match fault {
        Fault::Damaged => said(
            say::update::damaged(),
            Act::Retry,
            say::update::why_damaged(),
        ),
        Fault::Stopped { at } => (
            say::update::stopped_at(*at),
            Act::Retry,
            say::update::why_stopped().to_owned(),
        ),
        Fault::NoRoom { needs, folder } => (
            say::update::needs_room(megabytes(*needs)),
            Act::Retry,
            say::update::why_no_room(named(folder), megabytes(*needs)),
        ),
        Fault::NoRights { folder } => (
            say::update::cannot_write().to_owned(),
            Act::Show(folder.clone()),
            say::update::why_no_rights(named(folder)),
        ),
        Fault::Forbidden { folder } => (
            say::update::macos_said_no().to_owned(),
            Act::Allow,
            say::update::why_macos_said_no(named(folder)),
        ),
        Fault::Taken { folder } => (
            say::update::taken().to_owned(),
            Act::Retry,
            say::update::why_taken(named(folder)),
        ),
        Fault::WrongSignature => said(
            say::update::wrong_signature(),
            Act::Details,
            say::update::why_wrong_signature(),
        ),
        Fault::OldMacos { needs } => (
            say::update::needs_macos(needs),
            Act::Details,
            say::update::why_old_macos(needs),
        ),
        Fault::DoesNotBegin => said(
            say::update::did_not_start(),
            Act::Retry,
            say::update::why_does_not_begin(),
        ),
        Fault::AnotherVersion => said(
            say::update::did_not_work(),
            Act::Retry,
            say::update::why_another_version(),
        ),
        Fault::Cancelled | Fault::Elsewhere(_) | Fault::Tool { .. } => said(
            say::update::did_not_work(),
            Act::Retry,
            say::update::why_did_not_work(),
        ),
    }
}
