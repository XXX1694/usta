use super::*;

fn told(act: &str, stderr: &str) -> Snag {
    let error = GitError::Command {
        args: vec![act.to_owned()],
        stderr: stderr.to_owned(),
    };
    snag(&error, Path::new("/nowhere"))
}

#[test]
fn what_a_server_answers_leads_to_its_cause() {
    for (stderr, cause) in [
        (
            "To github.com:dev/shop.git\n ! [rejected]        cart -> cart (fetch first)\nerror: failed to push some refs",
            Snag::Behind,
        ),
        (
            " ! [rejected]        cart -> cart (non-fast-forward)",
            Snag::Behind,
        ),
        (
            "remote: Permission to usta-dev/shop.git denied to dev.\nfatal: unable to access 'https://github.com/usta-dev/shop.git/': The requested URL returned error: 403",
            Snag::NoAccess,
        ),
        (
            "ERROR: Permission to usta-dev/shop.git denied to dev.\nfatal: Could not read from remote repository.",
            Snag::NoAccess,
        ),
        (
            "fatal: could not read Username for 'https://github.com': terminal prompts disabled",
            Snag::SignIn,
        ),
        (
            "git@github.com: Permission denied (publickey).\nfatal: Could not read from remote repository.",
            Snag::SignIn,
        ),
        (
            "remote: Invalid username or token. Password authentication is not supported for Git operations.\nfatal: Authentication failed for 'https://github.com/dev/shop.git/'",
            Snag::SignIn,
        ),
        (
            "remote: Repository not found.\nfatal: repository 'https://github.com/dev/shop.git/' not found",
            Snag::NoSuchRepository,
        ),
        (
            "fatal: unable to access 'https://github.com/dev/shop.git/': Could not resolve host: github.com",
            Snag::Offline,
        ),
        (
            "ssh: connect to host github.com port 22: Operation timed out\nfatal: Could not read from remote repository.",
            Snag::Offline,
        ),
        ("Host key verification failed.", Snag::StrangeServer),
        (
            "remote: error: GH006: Protected branch update failed for refs/heads/main.\n ! [remote rejected] main -> main (protected branch hook declined)",
            Snag::Protected,
        ),
        (
            "remote: error: GH013: Repository rule violations found\nremote: - Push cannot contain secrets",
            Snag::Secret,
        ),
        (
            "remote: error: GH001: Large files detected. You may want to try Git Large File Storage",
            Snag::TooLarge,
        ),
        (
            " ! [remote rejected] cart -> cart (pre-receive hook declined)",
            Snag::ServerRefused,
        ),
        ("something new", Snag::Unknown),
    ] {
        assert_eq!(told("push", stderr), cause, "{stderr}");
    }
}

#[test]
fn what_took_too_long_is_not_said_to_be_the_server() {
    let told = |act: &str| snag(&GitError::TimedOut(act.to_owned()), Path::new("/nowhere"));
    assert_eq!(told("push --quiet origin"), Snag::PushTooLong);
    assert_eq!(told("fetch --quiet origin"), Snag::FetchTooLong);
    assert_eq!(told("status"), Snag::Unknown);
}

#[test]
fn git_names_the_folder_it_does_not_trust() {
    let refused = |stderr: &str| {
        untrusted_folder(&GitError::Command {
            args: vec!["status".to_owned()],
            stderr: stderr.to_owned(),
        })
    };
    let said = "fatal: detected dubious ownership in repository at '/Volumes/Work/it's mine'\nTo add an exception for this directory, call:\n\n\tgit config --global --add safe.directory '/Volumes/Work/it'\\''s mine'";
    assert_eq!(refused(said), Some("/Volumes/Work/it's mine".into()));
    assert_eq!(refused("fatal: something else"), None);
}

#[test]
fn a_mac_that_is_not_ready_is_told_apart_from_the_repository() {
    for (stderr, cause) in [
        (
            "xcrun: error: invalid active developer path (/Library/Developer/CommandLineTools), missing xcrun",
            Snag::NoGit,
        ),
        (
            "xcode-select: note: No developer tools were found, requesting install.",
            Snag::NoGit,
        ),
        (
            "You have not agreed to the Xcode license agreements. Please run 'sudo xcodebuild -license'",
            Snag::LicenceWaits,
        ),
        (
            "fatal: Unable to create '/work/.git/index.lock': File exists.",
            Snag::Busy,
        ),
        (
            "error: file write error: No space left on device",
            Snag::DiskFull,
        ),
        (
            "Author identity unknown\n\n*** Please tell me who you are.",
            Snag::NoIdentity,
        ),
        ("error: gpg failed to sign the data", Snag::Signing),
        (
            "fatal: detected dubious ownership in repository at '/Volumes/Work/shop'",
            Snag::ForeignOwner,
        ),
        (
            "error: Your local changes to the following files would be overwritten by merge:\n\tcart.ts",
            Snag::EditsInTheWay,
        ),
        ("error: open(\"a\"): Permission denied", Snag::MayNotWrite),
    ] {
        assert_eq!(told("commit", stderr), cause, "{stderr}");
    }
}
