use super::super::rules;
use super::around::{github_that_asks_for_a_password, way_to_be_known};
use super::*;
use ade_git::Halfway;

const EVERY: [Snag; 43] = [
    Snag::NoGit,
    Snag::LicenceWaits,
    Snag::Behind,
    Snag::SignIn,
    Snag::NoAccess,
    Snag::NoSuchRepository,
    Snag::Offline,
    Snag::PushTooLong,
    Snag::FetchTooLong,
    Snag::StrangeServer,
    Snag::Protected,
    Snag::ServerRefused,
    Snag::TooLarge,
    Snag::Secret,
    Snag::CommitCheck,
    Snag::PushCheck,
    Snag::CheckTooLong,
    Snag::MergeTooLong,
    Snag::MergeStands,
    Snag::MergePartlyThere,
    Snag::Disturbed,
    Snag::DisturbedWhileHidden,
    Snag::WentOn,
    Snag::PrivateInTheWay,
    Snag::Unfinished(Halfway::CherryPick),
    Snag::NoIdentity,
    Snag::Signing,
    Snag::DiskFull,
    Snag::Busy,
    Snag::MayNotWrite,
    Snag::ForeignOwner,
    Snag::Untrusted,
    Snag::EditsInTheWay,
    Snag::Unrelated,
    Snag::FirstCommit,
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
    let page = "https://github.com/usta-dev/shop".to_owned();
    let on_github = Around {
        page: Some(page.clone()),
        address: Some(page),
        ..Around::default()
    };
    let known = Around {
        has_answered: true,
        is_for_one_project: true,
        ..Around::default()
    };
    for around in [Around::default(), on_github, known] {
        let faults: Vec<Fault> = EVERY
            .iter()
            .map(|snag| {
                let fault = about_snag(*snag, &doing, around.clone());
                let is_left = LEFT_TO_THE_PERSON.contains(snag);
                assert_eq!(fault.answer().is_none(), is_left, "{snag:?} {around:?}");
                assert!(fault.main.is_none() || fault.main != fault.also, "{snag:?}");
                fault
            })
            .collect();
        rules::hold_for(&faults);
    }
}

#[test]
fn a_wrong_address_is_corrected_where_it_was_typed() {
    let session = SessionId::new();
    let typed = "https://gihub.com/dev/shop.git".to_owned();
    let faults: Vec<Fault> = [Snag::Offline, Snag::NoSuchRepository]
        .into_iter()
        .map(|snag| {
            let stopped = about_snag(snag, &doing(), Around::default());
            assert!(leads_nowhere(&stopped));
            about_an_address(typed.clone(), session, stopped)
        })
        .collect();
    rules::hold_for(&faults);
    for fault in faults {
        assert_eq!(
            fault.main,
            Some(Mend::AddServer(session, Some(typed.clone())))
        );
    }
    let behind = about_snag(Snag::Behind, &doing(), Around::default());
    assert!(!leads_nowhere(&behind), "the address was right");
}

#[test]
fn a_server_that_never_answered_may_have_a_wrong_address() {
    let also = |has_answered| {
        let around = Around {
            has_answered,
            ..Around::default()
        };
        about_snag(Snag::Offline, &doing(), around).also
    };
    assert!(matches!(also(false), Some(Mend::AddServer(_, _))));
    assert_eq!(also(true), None);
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
    assert_eq!(
        about_snag(Snag::CommitCheck, &doing, Around::default()).answer(),
        None
    );
}

#[test]
fn the_folder_git_names_is_trusted_not_the_one_inside_it() {
    let error = GitError::Command {
        args: vec!["commit".to_owned()],
        stderr: "fatal: detected dubious ownership in repository at '/Volumes/Work'".to_owned(),
    };
    let fault = about_git(&error, &doing());
    let top = Errand::TrustFolder("/Volumes/Work".into());
    assert_eq!(fault.main, Some(Mend::Run(top)));
    assert_eq!(
        fault.command(),
        Some("git config --global --add safe.directory '/Volumes/Work'")
    );
}

#[test]
fn a_private_file_in_the_way_is_shown_in_finder() {
    let error = GitError::InTheWay(vec![".env.development".to_owned()]);
    let fault = about_git(&error, &doing());
    let file = PathBuf::from("/work/shop/.env.development");
    assert_eq!(fault.main, Some(Mend::Reveal(file)));
    assert!(
        fault
            .details()
            .is_some_and(|raw| raw.contains(".env.development"))
    );
    assert!(fault.is_private, "a name of a file is not copied");
}

#[test]
fn names_of_files_are_never_copied() {
    let refused = |stderr: &str| GitError::Command {
        args: vec!["merge".to_owned()],
        stderr: stderr.to_owned(),
    };
    for error in [
        refused("error: Your local changes would be overwritten by merge:\n\tpayroll.xls"),
        refused("remote: error: File payroll.xls is 120 MB; GH001: Large files detected"),
        refused("remote: - Push cannot contain secrets\nremote: path: payroll.xls:3"),
        GitError::EditsInTheWay(vec!["payroll.xls".to_owned()]),
        GitError::Strangers(vec!["payroll.xls".to_owned()]),
        GitError::Strangers(vec!["README.md".to_owned()]),
        GitError::Conflicted("payroll.xls".to_owned()),
        refused(
            "gpg: skipped \"Anna Smith <anna@example.com>\": No secret key\nerror: gpg failed to sign the data",
        ),
        refused("error: unable to write file payroll.xls: No space left on device"),
        refused("error: open(\"payroll.xls\"): Permission denied"),
    ] {
        let fault = about_git(&error, &doing());
        assert!(fault.is_private, "{error}");
    }
}

#[test]
fn the_agent_is_told_which_folder_holds_a_merge_somebody_disturbed() {
    for snag in [Snag::WentOn, Snag::MergePartlyThere, Snag::MergeStands] {
        let fault = about_snag(snag, &doing(), Around::default());
        let Some(Mend::Ask(_, words)) = &fault.main else {
            panic!("{snag:?} asks nobody");
        };
        assert!(words.ends_with("The folder is /work/shop"), "{words}");
        assert!(!words.contains("this folder") && !words.contains("the server"));
    }
}

#[test]
fn a_first_push_to_github_leads_to_its_sign_in_and_to_no_password() {
    let address = "https://github.com/harbor/app.git";
    let repo = github_that_asks_for_a_password(address).unwrap();
    for other in [
        "git@github.com:harbor/app.git",
        "https://ghp_x1@github.com/harbor/app.git",
        "https://gitlab.com/harbor/app.git",
        "https://git.example.com/harbor/app.git",
    ] {
        assert_eq!(github_that_asks_for_a_password(other), None, "{other}");
    }
    let around = Around {
        signs_in: Some(Mend::Run(Errand::SignIn(repo))),
        ..Around::default()
    };
    let fault = about_snag(Snag::SignIn, &doing(), around);
    let command = fault.main.as_ref().and_then(Mend::line);
    assert_eq!(
        command.as_deref(),
        Some("gh auth login --hostname github.com")
    );
    let fault = about_snag(Snag::SignIn, &doing(), Around::default());
    assert!(matches!(fault.main, Some(Mend::PushInTerminal(_))));
}

#[test]
fn who_is_signed_in_is_not_sent_to_sign_in_again() {
    let repo = github_that_asks_for_a_password("https://github.com/harbor/app.git").unwrap();
    let told = |is_signed_in: bool, asks_gh: bool| {
        let around = Around {
            signs_in: way_to_be_known(&repo, is_signed_in, asks_gh),
            ..Around::default()
        };
        about_snag(Snag::SignIn, &doing(), around)
    };
    let fault = told(true, false);
    assert_eq!(
        fault.main.as_ref().and_then(Mend::line).as_deref(),
        Some("gh auth setup-git --hostname github.com")
    );
    rules::hold_for(&[fault]);
    let fault = told(true, true);
    assert!(
        matches!(fault.main, Some(Mend::PushInTerminal(_))),
        "neither window would change a thing"
    );
    let signs_in = |fault: &Fault| matches!(fault.main, Some(Mend::Run(Errand::LetGitAsk(_))));
    assert!(!signs_in(&told(false, false)) && !signs_in(&told(false, true)));
}

#[test]
fn only_what_the_clock_ended_counts_as_run_out_of_time() {
    for snag in EVERY {
        let is_of_the_clock = matches!(snag, Snag::CheckTooLong | Snag::PushTooLong);
        assert_eq!(ran_out_of_time(name_of(snag)), is_of_the_clock, "{snag:?}");
    }
}
