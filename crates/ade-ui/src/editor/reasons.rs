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

    fn words(self, who: Option<&str>) -> SharedString {
        match self {
            Reason::Clash { .. } => match who {
                Some(who) => say::code::he_changed_the_same(who).into(),
                None => say::code::the_same_changed().into(),
            },
            Reason::ChooseFirst(places) => say::code::choose_first(places).into(),
            Reason::ClashOfLargeFiles => match who {
                Some(who) => say::code::he_changed_a_large_file(who).into(),
                None => say::code::a_large_file_changed().into(),
            },
            Reason::GoneThere => say::code::gone_there(who.unwrap_or_default()).into(),
            Reason::GoneHere => say::code::gone_here(who.unwrap_or_default()).into(),
            Reason::GoneOnBothSides => say::code::gone_on_both_sides().into(),
            Reason::NotByLines => say::code::not_by_lines(who.unwrap_or_default()).into(),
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

pub fn told(reasons: &[Reason], who: Option<&str>) -> Option<Told> {
    let reason = *reasons.iter().min_by_key(|reason| reason.rank())?;
    let more = reasons.len() - 1;
    Some(Told {
        reason,
        words: reason.words(who),
        acts: reason.acts(),
        more: (more > 0).then(|| say::code::more_reasons(more).into()),
        place: reason.place(),
        waits: reason.waits(),
    })
}

#[cfg(test)]
mod tests {
    use ade_words::{Tongue, said_in};

    use super::*;

    const EVERY: [Reason; 25] = [
        Reason::Clash { at: 0, places: 2 },
        Reason::GoneThere,
        Reason::NotByLines,
        Reason::WrittenOver { at: 0, places: 2 },
        Reason::Torn,
        Reason::Gone,
        Reason::NotSaved(Unsaved::DiskFull),
        Reason::MarksLeft,
        Reason::NotToldToGit,
        Reason::Restored,
        Reason::LeftUnsaved,
        Reason::OnlyRead(Why::NotUtf8("Windows-1251")),
        Reason::OnlyRead(Why::NoPermission),
        Reason::OnlyRead(Why::Locked),
        Reason::TooLarge(68 * 1024 * 1024),
        Reason::NotText,
        Reason::Settled,
        Reason::Rewritten(1),
        Reason::Joined(2),
        Reason::Private,
        Reason::MayServe("gopls"),
        Reason::ServerFell("gopls"),
        Reason::ServerSilent("gopls"),
        Reason::NoServer {
            program: "gopls",
            install: "",
        },
        Reason::Swept {
            places: 12,
            files: 3,
        },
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
                let acts: Vec<SharedString> = told.acts.iter().map(|act| act.label(who)).collect();
                let more = told.more.unwrap_or_default();
                format!("{} | {} | {more}", told.words, acts.join(", "))
            })
        };
        let said = |reasons: &[Reason], tongue| said_of(None, reasons, tongue);
        let full = Reason::NotSaved(Unsaved::DiskFull);
        let foreign = Reason::OnlyRead(Why::NotUtf8("Windows-1251"));
        assert_eq!(
            said(&[Reason::Private, full], Tongue::English),
            "Not saved: the disk is full. Your text is here. | Try again | and 1 more reason"
        );
        assert_eq!(
            said(&[Reason::Private, full], Tongue::Russian),
            "Не сохранено: на диске нет места. Ваш текст здесь. | Ещё раз | и ещё 1 причина"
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
        let clash = [Reason::Clash { at: 0, places: 2 }, Reason::Private];
        assert_eq!(
            said_of(Some("Claude"), &clash, Tongue::Russian),
            "Claude изменил те же строки. Ваш текст не тронут. | Оставить всё моё, Взять всё от \
             Claude | и ещё 1 причина"
        );
        assert_eq!(
            said(&[Reason::ChooseFirst(2)], Tongue::Russian),
            "Не сохранено: сначала выберите в 2 местах. | Следующее место | "
        );
        assert_eq!(
            said(&[Reason::MayServe("tsc")], Tongue::Russian),
            "Показывать ошибки в коде? Для этого запустится tsc и код проекта. | Включить, Не в \
             этом проекте | "
        );
        let over = [Reason::WrittenOver { at: 0, places: 2 }];
        assert_eq!(
            said_of(Some("Claude"), &over, Tongue::English),
            "Claude wrote over your save in 2 places. | Put all mine back, Leave it | "
        );
        assert_eq!(
            said_of(Some("main"), &[Reason::GoneThere], Tongue::Russian),
            "В main файл удалён, у вас изменён. | Оставить мой, Удалить | "
        );
        let swept = [Reason::Swept {
            places: 12,
            files: 3,
        }];
        assert_eq!(
            said(&swept, Tongue::Russian),
            "Изменено 12 мест в 3 файлах. | Отменить, Закрыть | "
        );
        assert_eq!(
            said(&[Reason::LeftUnsaved], Tongue::Russian),
            "Ещё не сохранено. | Сохранить, Выбросить | "
        );
        assert_eq!(told(&over, None).unwrap().place, Some((1, 2)));
        assert!(told(&over, None).unwrap().waits && !told(&joined, None).unwrap().waits);
    }
}
