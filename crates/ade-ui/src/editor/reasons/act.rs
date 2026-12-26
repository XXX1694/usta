use ade_words as say;
use gpui_kit::SharedString;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    TryAgain,
    Save,
    CreateAgain,
    Discard,
    ShowInFinder,
    OpenIn,
    Close,
    ShowJoined,
    TakeJoinedBack,
    KeepAllMine,
    TakeAllOthers,
    KeepMine,
    TakeOther,
    NextPlace,
    PutAllBack,
    LeaveIt,
    ShowRewritten,
    PutEarlierBack,
    LeaveTorn,
    StartServer,
    NotHere,
    StartAgain,
    CopyLastWords,
    CopyInstall,
    DoNotShow,
    SweepBack,
    ForgetTheSweep,
    KeepMyFile,
    TakeTheirFile,
    DeleteTheFile,
    ShowTheMarks,
    TheFileIsSettled,
}

impl Act {
    pub fn is_first(self) -> bool {
        matches!(
            self,
            Act::Save
                | Act::CreateAgain
                | Act::NextPlace
                | Act::StartServer
                | Act::TheFileIsSettled
        )
    }

    pub fn is_undone_by_a_key(self) -> bool {
        matches!(
            self,
            Act::KeepAllMine | Act::TakeAllOthers | Act::PutAllBack
        )
    }

    pub fn label(self, who: Option<&str>) -> SharedString {
        match self {
            Act::TakeAllOthers => match who {
                Some(who) => return say::code::take_all_from(who).into(),
                None => say::code::take_all_from_disk(),
            },
            Act::TakeOther => match who {
                Some(who) => return say::code::take_from(who).into(),
                None => say::code::take_from_disk(),
            },
            Act::TryAgain => say::common::try_again(),
            Act::Save => say::code::save(),
            Act::CreateAgain => say::code::create_again(),
            Act::Discard => say::code::discard(),
            Act::ShowInFinder => say::common::show_in_finder(),
            Act::OpenIn => say::code::open_in_dots(),
            Act::Close | Act::ForgetTheSweep => say::common::close(),
            Act::ShowJoined | Act::ShowRewritten | Act::ShowTheMarks => say::code::show(),
            Act::TakeJoinedBack => say::code::take_back(),
            Act::KeepAllMine => say::code::keep_all_mine(),
            Act::KeepMine => say::code::keep_mine(),
            Act::NextPlace => say::code::next_place(),
            Act::PutAllBack => say::code::put_all_back(),
            Act::LeaveIt | Act::LeaveTorn => say::code::leave_it(),
            Act::PutEarlierBack => say::code::put_earlier_back(),
            Act::StartServer => say::code::start_server(),
            Act::NotHere => say::code::not_here(),
            Act::StartAgain => say::code::start_again(),
            Act::CopyLastWords => say::code::copy_last_words(),
            Act::CopyInstall => say::code::copy_install(),
            Act::DoNotShow => say::code::do_not_show(),
            Act::SweepBack => say::code::take_back(),
            Act::KeepMyFile => say::code::keep_my_file(),
            Act::TakeTheirFile => say::code::take_their_file(),
            Act::DeleteTheFile => say::code::delete_the_file(),
            Act::TheFileIsSettled => say::code::the_file_is_settled(),
        }
        .into()
    }
}
