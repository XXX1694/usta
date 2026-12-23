use super::super::rules;
use super::*;
use ade_git::Halfway;

const EVERY: [Snag; 34] = [
    Snag::NoGit,
    Snag::LicenceWaits,
    Snag::Behind,
    Snag::SignIn,
    Snag::NoAccess,
    Snag::NoSuchRepository,
    Snag::Offline,
    Snag::NoAnswer,
    Snag::StrangeServer,
    Snag::Protected,
    Snag::ServerRefused,
    Snag::TooLarge,
    Snag::Secret,
    Snag::CommitCheck,
    Snag::PushCheck,
    Snag::CheckTooLong,
    Snag::MergeTooLong,
    Snag::Unfinished(Halfway::CherryPick),
    Snag::NoIdentity,
    Snag::Signing,
    Snag::DiskFull,
    Snag::Busy,
    Snag::MayNotWrite,
    Snag::ForeignOwner,
    Snag::EditsInTheWay,
    Snag::Unrelated,
    Snag::Changed,
    Snag::Conflicted,
    Snag::NoRemote,
    Snag::NoBranch,
    Snag::NothingToCommit,
    Snag::NoMessage,
    Snag::NoRepository,
    Snag::Unknown,
];

const LEFT_TO_THE_PERSON: [Snag; 4] = [
    Snag::EditsInTheWay,
    Snag::Changed,
    Snag::NothingToCommit,
    Snag::NoMessage,
];

fn doing() -> Doing {
    Doing {
        root: PathBuf::from("/work/shop"),
        session: Some(SessionId::new()),
        action: Some(GitAction::OpenPr),
    }
}

#[test]
fn every_way_git_can_stop_has_plain_words_and_a_way_out() {
    let doing = doing();
    let faults: Vec<Fault> = EVERY
        .iter()
        .map(|snag| {
            let page = Some("https://github.com/usta-dev/shop".to_owned());
            let fault = about_snag(*snag, &doing, page);
            let is_left = LEFT_TO_THE_PERSON.contains(snag);
            assert_eq!(fault.answer().is_none(), is_left, "{snag:?}");
            fault
        })
        .collect();
    rules::hold_for(&faults);
}

#[test]
fn what_git_said_is_in_the_details_only() {
    let error = GitError::Command {
        args: vec!["push".to_owned(), "--quiet".to_owned()],
        stderr: " ! [rejected]  cart -> cart (fetch first)\nhint: 'git pull'".to_owned(),
    };
    let fault = about_git(&error, &doing());
    assert_eq!(fault.headline(), "The server has commits you do not have");
    assert_eq!(fault.answer(), Some("Get them and push"));
    assert!(!fault.advice().contains("git pull"));
    assert!(
        fault
            .details()
            .is_some_and(|raw| raw.contains("fetch first"))
    );
}

#[test]
fn without_a_session_nobody_is_asked() {
    let doing = Doing {
        session: None,
        ..doing()
    };
    assert_eq!(about_snag(Snag::CommitCheck, &doing, None).answer(), None);
}
