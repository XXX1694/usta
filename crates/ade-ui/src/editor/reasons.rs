mod act;

use ade_files::Why;
use ade_words as say;
use gpui_kit::SharedString;

pub use self::act::Act;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsaved {
    DiskFull,
    WriteFailed,
    ChangedThere,
    Locked,
    NoAccess,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Clash {
        at: usize,
        places: usize,
    },
    ChooseFirst(usize),
    ClashOfLargeFiles,
    GoneThere,
    GoneHere,
    GoneOnBothSides,
    NotByLines,
    MarksLeft,
    NotToldToGit,
    WrittenOver {
        at: usize,
        places: usize,
    },
    Torn,
    Gone,
    NotSaved(Unsaved),
    Restored,
    LeftUnsaved,
    OnlyRead(Why),
    TooLarge(u64),
    NotText,
    Rewritten(usize),
    Joined(usize),
    Settled,
    Private,
    MayServe(&'static str),
    ServerFell(&'static str),
    ServerSilent(&'static str),
    NoServer {
        program: &'static str,
        install: &'static str,
    },
    Swept {
        places: usize,
        files: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who<'a> {
    Agent(&'a str),
    Branch(&'a str),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told {
    pub reason: Reason,
    pub words: SharedString,
    pub acts: &'static [Act],
    pub more: Option<SharedString>,
    pub place: Option<(usize, usize)>,
    pub waits: bool,
}

impl Reason {
    fn rank(self) -> u8 {
        match self {
            Reason::Clash { .. } | Reason::ChooseFirst(_) | Reason::ClashOfLargeFiles => 0,
            Reason::GoneThere | Reason::GoneHere | Reason::GoneOnBothSides | Reason::NotByLines => {
                0
            }
            Reason::WrittenOver { .. } => 1,
            Reason::Torn => 2,
            Reason::Gone => 3,
            Reason::NotSaved(_) => 4,
            Reason::MarksLeft | Reason::NotToldToGit => 5,
            Reason::Restored | Reason::LeftUnsaved => 6,
            Reason::OnlyRead(Why::NotUtf8(_)) => 7,
            Reason::OnlyRead(Why::NoPermission | Why::Locked) => 8,
            Reason::TooLarge(_) => 9,
            Reason::NotText => 10,
            Reason::Settled => 11,
            Reason::Rewritten(_) => 12,
            Reason::Joined(_) => 13,
            Reason::Private => 14,
            Reason::MayServe(_) => 15,
            Reason::ServerFell(_) | Reason::ServerSilent(_) => 16,
            Reason::NoServer { .. } => 17,
            Reason::Swept { .. } => 18,
        }
    }

    pub(super) fn is_of_a_place(self) -> bool {
        matches!(self, Reason::Clash { .. } | Reason::ChooseFirst(_))
    }

    fn is_an_offer(self) -> bool {
        matches!(self, Reason::MayServe(_) | Reason::NoServer { .. })
    }

    fn waits(self) -> bool {
        matches!(
            self,
            Reason::Clash { .. }
                | Reason::ChooseFirst(_)
                | Reason::ClashOfLargeFiles
                | Reason::GoneThere
                | Reason::GoneHere
                | Reason::GoneOnBothSides
                | Reason::NotByLines
                | Reason::MarksLeft
                | Reason::NotToldToGit
                | Reason::WrittenOver { .. }
                | Reason::Torn
        )
    }

    fn place(self) -> Option<(usize, usize)> {
        match self {
            Reason::Clash { at, places } | Reason::WrittenOver { at, places } if places > 1 => {
                Some((at + 1, places))
            }
            _ => None,
        }
    }

    fn words(self, who: Option<Who>) -> SharedString {
        let (who, branch) = match who {
            Some(Who::Agent(who)) => (Some(who), None),
            Some(Who::Branch(branch)) => (None, Some(branch)),
            None => (None, None),
        };
        let other = branch.unwrap_or_default();
        match self {
            Reason::Clash { .. } => match who {
                _ if branch.is_some() => say::code::the_same_changed_in(other).into(),
                Some(who) => say::code::he_changed_the_same(who).into(),
                None => say::code::the_same_changed().into(),
            },
            Reason::ChooseFirst(places) => say::code::choose_first(places).into(),
            Reason::ClashOfLargeFiles => match who {
                _ if branch.is_some() => say::code::a_large_file_changed_in(other).into(),
                Some(who) => say::code::he_changed_a_large_file(who).into(),
                None => say::code::a_large_file_changed().into(),
            },
            Reason::GoneThere => say::code::gone_there(other).into(),
            Reason::GoneHere => say::code::gone_here(other).into(),
            Reason::GoneOnBothSides => say::code::gone_on_both_sides().into(),
            Reason::NotByLines => say::code::not_by_lines(other).into(),
            Reason::MarksLeft => say::code::marks_left().into(),
            Reason::NotToldToGit => say::code::not_told_to_git().into(),
            Reason::WrittenOver { places, .. } => match who {
                Some(who) => say::code::he_wrote_over(places, who).into(),
                None => say::code::was_written_over(places).into(),
            },
            Reason::Rewritten(places) => match who {
                Some(who) => say::code::he_rewrote(places, who).into(),
                None => say::code::was_rewritten(places).into(),
            },
            Reason::Settled => say::code::all_settled().into(),
            Reason::Torn => say::code::torn().into(),
            Reason::Restored => say::code::restored().into(),
            Reason::Gone => say::code::gone().into(),
            Reason::NotSaved(why) => why.words().into(),
            Reason::LeftUnsaved => say::code::left_unsaved().into(),
            Reason::OnlyRead(Why::NotUtf8(name)) => say::code::not_utf8(name).into(),
            Reason::OnlyRead(Why::NoPermission) => say::code::no_access().into(),
            Reason::OnlyRead(Why::Locked) => say::code::locked().into(),
            Reason::TooLarge(bytes) => say::code::too_large(say::figures::disk(bytes)).into(),
            Reason::NotText => say::code::not_text().into(),
            Reason::Joined(places) => match who {
                Some(who) => say::code::he_joined(places, who).into(),
                None => say::code::the_disk_joined(places).into(),
            },
            Reason::Private => say::code::private_file().into(),
            Reason::MayServe(program) => say::code::hints_run_the_code(program).into(),
            Reason::ServerFell(program) => say::code::server_fell(program).into(),
            Reason::ServerSilent(program) => say::code::server_silent(program).into(),
            Reason::NoServer { program, .. } => say::code::no_server(program).into(),
            Reason::Swept { places, files } => {
                let places = say::code::so_many_places(places);
                say::code::swept(say::code::in_so_many_files(files, places)).into()
            }
        }
    }

    fn acts(self) -> &'static [Act] {
        match self {
            Reason::Clash { places: 1, .. } | Reason::Settled => &[],
            Reason::Clash { .. } => &[Act::KeepAllMine, Act::TakeAllOthers],
            Reason::ChooseFirst(_) => &[Act::NextPlace],
            Reason::ClashOfLargeFiles => &[Act::KeepMine, Act::TakeOther],
            Reason::GoneThere => &[Act::KeepMyFile, Act::DeleteTheFile],
            Reason::GoneHere => &[Act::TakeTheirFile, Act::DeleteTheFile],
            Reason::GoneOnBothSides => &[Act::DeleteTheFile],
            Reason::NotByLines => &[Act::KeepMyFile, Act::TakeTheirFile],
            Reason::MarksLeft => &[Act::ShowTheMarks],
            Reason::NotToldToGit => &[Act::TheFileIsSettled],
            Reason::WrittenOver { places: 1, .. } => &[],
            Reason::WrittenOver { .. } => &[Act::PutAllBack, Act::LeaveIt],
            Reason::Rewritten(_) => &[Act::ShowRewritten, Act::LeaveIt],
            Reason::Gone => &[Act::CreateAgain, Act::Close],
            Reason::NotSaved(Unsaved::ChangedThere) | Reason::Private => &[],
            Reason::NotSaved(Unsaved::DiskFull | Unsaved::WriteFailed) => &[Act::TryAgain],
            Reason::NotSaved(Unsaved::Locked | Unsaved::NoAccess) => {
                &[Act::TryAgain, Act::ShowInFinder]
            }
            Reason::Restored | Reason::LeftUnsaved => &[Act::Save, Act::Discard],
            Reason::Torn => &[Act::PutEarlierBack, Act::LeaveTorn],
            Reason::OnlyRead(Why::NoPermission | Why::Locked) => &[Act::ShowInFinder],
            Reason::OnlyRead(Why::NotUtf8(_)) | Reason::TooLarge(_) | Reason::NotText => {
                &[Act::OpenIn]
            }
            Reason::Joined(_) => &[Act::ShowJoined, Act::TakeJoinedBack],
            Reason::MayServe(_) => &[Act::StartServer, Act::NotHere],
            Reason::ServerFell(_) => &[Act::StartAgain, Act::CopyLastWords],
            Reason::ServerSilent(_) => &[Act::StartAgain],
            Reason::NoServer { .. } => &[Act::CopyInstall, Act::DoNotShow],
            Reason::Swept { .. } => &[Act::SweepBack, Act::ForgetTheSweep],
        }
    }
}

impl Unsaved {
    pub(super) fn words(self) -> &'static str {
        match self {
            Unsaved::DiskFull => say::code::disk_full(),
            Unsaved::WriteFailed => say::code::write_failed(),
            Unsaved::ChangedThere => say::code::changed_there(),
            Unsaved::Locked => say::code::locked_since(),
            Unsaved::NoAccess => say::code::no_access_since(),
        }
    }
}

pub fn told(reasons: &[Reason], who: Option<Who>) -> Option<Told> {
    let reason = *reasons.iter().min_by_key(|reason| reason.rank())?;
    let causes = reasons.iter().filter(|reason| !reason.is_an_offer());
    let more = causes.count() - usize::from(!reason.is_an_offer());
    Some(Told {
        reason,
        words: reason.words(who),
        acts: reason.acts(),
        more: (more > 0).then(|| say::code::reasons_besides(more).into()),
        place: reason.place(),
        waits: reason.waits(),
    })
}

#[cfg(test)]
mod tests;
