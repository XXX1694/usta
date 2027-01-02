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
                let is_left = |it: Reason| it != wanted && !it.is_an_offer();
                let has_more = pair.into_iter().any(is_left);
                assert_eq!(told.more.is_some(), has_more, "{pair:?}");
            }
        }
    }
    assert_eq!(told(&[], None), None);
}

#[test]
fn a_reason_says_what_happened_and_what_can_be_done() {
    let said_of = |who: Option<&str>, reasons: &[Reason], tongue| {
        let named = who.map(|who| match who {
            "Claude" => Who::Agent(who),
            _ => Who::Branch(who),
        });
        said_in(tongue, || {
            let told = told(reasons, named).unwrap();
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
        "Not saved: the disk is full. Your text is here. | Try again | 1 more reason"
    );
    assert_eq!(
        said(&[Reason::Private, full], Tongue::Russian),
        "Не сохранено: на диске нет места. Ваш текст здесь. | Ещё раз | Ещё 1 причина"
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
         Claude | Ещё 1 причина"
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
        "Не сохранено. | Сохранить, Отменить правки | "
    );
    assert_eq!(told(&over, None).unwrap().place, Some((1, 2)));
    assert!(told(&over, None).unwrap().waits && !told(&joined, None).unwrap().waits);
}

#[test]
fn an_offer_is_no_cause() {
    let offer = Reason::MayServe("tsc");
    let more = |reasons: &[Reason]| told(reasons, None).unwrap().more.is_some();
    assert!(!more(&[Reason::LeftUnsaved, offer]));
    assert!(!more(&[offer]));
    assert!(more(&[Reason::LeftUnsaved, offer, Reason::Private]));
}

#[test]
fn a_branch_is_a_place_and_nobody_who_does_something() {
    let said = |reason: Reason| {
        let words = || {
            told(&[reason], Some(Who::Branch("round-prices")))
                .unwrap()
                .words
        };
        said_in(Tongue::Russian, words).to_string()
    };
    assert_eq!(
        said(Reason::Clash { at: 0, places: 1 }),
        "В round-prices изменены те же строки. Ваш текст не тронут."
    );
    assert_eq!(
        said(Reason::ClashOfLargeFiles),
        "Этот большой файл изменён и в round-prices."
    );
    for reason in [
        Reason::Joined(1),
        Reason::Rewritten(1),
        Reason::WrittenOver { at: 0, places: 1 },
    ] {
        assert!(!said(reason).contains("round-prices"), "{reason:?}");
    }
}
