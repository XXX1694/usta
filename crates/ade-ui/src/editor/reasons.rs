use ade_files::Why;
use ade_words as say;
use gpui_kit::SharedString;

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
    Gone,
    NotSaved(Unsaved),
    LeftUnsaved,
    OnlyRead(Why),
    TooLarge(u64),
    NotText,
    Joined(usize),
    Private,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    TryAgain,
    CreateAgain,
    Discard,
    ShowInFinder,
    OpenIn,
    Close,
    ShowJoined,
    TakeJoinedBack,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told {
    pub reason: Reason,
    pub words: SharedString,
    pub acts: &'static [Act],
    pub more: Option<SharedString>,
}

impl Reason {
    fn rank(self) -> u8 {
        match self {
            Reason::Gone => 0,
            Reason::NotSaved(_) => 1,
            Reason::LeftUnsaved => 2,
            Reason::OnlyRead(Why::NotUtf8(_)) => 3,
            Reason::OnlyRead(Why::NoPermission | Why::Locked) => 4,
            Reason::TooLarge(_) => 5,
            Reason::NotText => 6,
            Reason::Joined(_) => 7,
            Reason::Private => 8,
        }
    }

    fn words(self, who: Option<&str>) -> SharedString {
        match self {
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
        }
    }

    fn acts(self) -> &'static [Act] {
        match self {
            Reason::Gone => &[Act::CreateAgain, Act::Close],
            Reason::NotSaved(Unsaved::ChangedThere) | Reason::Private => &[],
            Reason::NotSaved(Unsaved::DiskFull | Unsaved::WriteFailed) => &[Act::TryAgain],
            Reason::NotSaved(Unsaved::Locked | Unsaved::NoAccess) => {
                &[Act::TryAgain, Act::ShowInFinder]
            }
            Reason::LeftUnsaved => &[Act::Discard],
            Reason::OnlyRead(Why::NoPermission | Why::Locked) => &[Act::ShowInFinder],
            Reason::OnlyRead(Why::NotUtf8(_)) | Reason::TooLarge(_) | Reason::NotText => {
                &[Act::OpenIn]
            }
            Reason::Joined(_) => &[Act::ShowJoined, Act::TakeJoinedBack],
        }
    }
}

impl Unsaved {
    fn words(self) -> &'static str {
        match self {
            Unsaved::DiskFull => say::code::disk_full(),
            Unsaved::WriteFailed => say::code::write_failed(),
            Unsaved::ChangedThere => say::code::changed_there(),
            Unsaved::Locked => say::code::locked_since(),
            Unsaved::NoAccess => say::code::no_access_since(),
        }
    }
}

impl Act {
    pub fn label(self) -> &'static str {
        match self {
            Act::TryAgain => say::common::try_again(),
            Act::CreateAgain => say::code::create_again(),
            Act::Discard => say::code::discard(),
            Act::ShowInFinder => say::common::show_in_finder(),
            Act::OpenIn => say::code::open_in_dots(),
            Act::Close => say::common::close(),
            Act::ShowJoined => say::code::show(),
            Act::TakeJoinedBack => say::code::take_back(),
        }
    }
}

pub fn told(reasons: &[Reason], who: Option<&str>) -> Option<Told> {
    let reason = *reasons.iter().min_by_key(|reason| reason.rank())?;
    let more = reasons.len() - 1;
    Some(Told {
        reason,
        words: reason.words(who),
        acts: reason.acts(),
        more: (more > 0).then(|| say::code::more_reasons(more).into()),
    })
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, said_in};

    use super::*;

    const EVERY: [Reason; 10] = [
        Reason::Gone,
        Reason::NotSaved(Unsaved::DiskFull),
        Reason::LeftUnsaved,
        Reason::OnlyRead(Why::NotUtf8("Windows-1251")),
        Reason::OnlyRead(Why::NoPermission),
        Reason::OnlyRead(Why::Locked),
        Reason::TooLarge(68 * 1024 * 1024),
        Reason::NotText,
        Reason::Joined(2),
        Reason::Private,
    ];

    #[test]
    fn of_any_two_reasons_the_elder_one_is_told() {
        for (at, elder) in EVERY.into_iter().enumerate() {
            for younger in &EVERY[at + 1..] {
                let is_the_same = elder.rank() == younger.rank();
                for pair in [[elder, *younger], [*younger, elder]] {
                    let told = told(&pair, None).unwrap();
                    let wanted = if is_the_same { pair[0] } else { elder };
                    assert_eq!(told.reason, wanted, "{pair:?}");
                    assert!(told.more.is_some());
                }
            }
        }
        assert_eq!(told(&[], None), None);
    }

    #[test]
    fn a_reason_says_what_happened_and_what_can_be_done() {
        let said_of = |who: Option<&str>, reasons: &[Reason], tongue| {
            said_in(tongue, || {
                let told = told(reasons, who).unwrap();
                let acts: Vec<&str> = told.acts.iter().map(|act| act.label()).collect();
                let more = told.more.unwrap_or_default();
                format!("{} | {} | {more}", told.words, acts.join(", "))
            })
        };
        let said = |reasons: &[Reason], tongue| said_of(None, reasons, tongue);
        let full = Reason::NotSaved(Unsaved::DiskFull);
        let foreign = Reason::OnlyRead(Why::NotUtf8("Windows-1251"));
        assert_eq!(
            said(&[Reason::Private, full], Tongue::English),
            "Not saved: the disk is full. Your text is here. | Try again | 1 more"
        );
        assert_eq!(
            said(&[Reason::Private, full], Tongue::Russian),
            "Не сохранено: на диске нет места. Ваш текст здесь. | Ещё раз | ещё 1"
        );
        assert_eq!(
            said(&[foreign], Tongue::English),
            "Windows-1251, read only. Usta writes UTF-8 only. | Open in… | "
        );
        assert_eq!(
            said(&[Reason::TooLarge(68 << 20)], Tongue::English),
            "68 MB, too large to edit here. | Open in… | "
        );
        assert_eq!(
            said(&[Reason::NotSaved(Unsaved::Locked)], Tongue::English),
            "Not saved: the file is locked. Your text is here. | Try again, Show in Finder | "
        );
        let joined = [Reason::Joined(2)];
        assert_eq!(
            said_of(Some("Claude"), &joined, Tongue::Russian),
            "Claude изменил здесь 2 других места. Ваши правки целы. | Показать, Отменить | "
        );
        assert_eq!(
            said(&[Reason::Joined(1)], Tongue::English),
            "1 other place changed on disk. Your edits are intact. | Show, Undo | "
        );
    }
}
