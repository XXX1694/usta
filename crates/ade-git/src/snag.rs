use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::error::GitError;
use crate::halfway::Halfway;
use crate::repo;
use crate::run::Git;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Snag {
    NoGit,
    LicenceWaits,
    Behind,
    SignIn,
    NoAccess,
    NoSuchRepository,
    Offline,
    NoAnswer,
    StrangeServer,
    Protected,
    ServerRefused,
    TooLarge,
    Secret,
    CommitCheck,
    PushCheck,
    CheckTooLong,
    MergeTooLong,
    Unfinished(Halfway),
    NoIdentity,
    Signing,
    DiskFull,
    Busy,
    MayNotWrite,
    ForeignOwner,
    EditsInTheWay,
    Unrelated,
    Changed,
    Conflicted,
    NoRemote,
    NoBranch,
    NothingToCommit,
    NoMessage,
    NoRepository,
    Unknown,
}

type Signs = (&'static [&'static str], Snag);

const ANYWHERE: [Signs; 10] = [
    (
        &["license agreements", "xcodebuild -license"],
        Snag::LicenceWaits,
    ),
    (
        &[
            "xcrun: error",
            "xcode-select: error",
            "xcode-select: note",
            "no developer tools were found",
        ],
        Snag::NoGit,
    ),
    (&["no space left on device"], Snag::DiskFull),
    (
        &[
            ".lock': file exists",
            "another git process seems to be running",
        ],
        Snag::Busy,
    ),
    (&["dubious ownership"], Snag::ForeignOwner),
    (
        &[
            "please tell me who you are",
            "unable to auto-detect email address",
            "empty ident name",
        ],
        Snag::NoIdentity,
    ),
    (
        &[
            "failed to sign the data",
            "couldn't sign message",
            "couldn't load public key",
            "no secret key",
        ],
        Snag::Signing,
    ),
    (
        &[
            "would be overwritten by merge",
            "would be overwritten by checkout",
        ],
        Snag::EditsInTheWay,
    ),
    (&["unrelated histories"], Snag::Unrelated),
    (&["you have unmerged files"], Snag::Conflicted),
];

const FROM_THE_SERVER: [Signs; 10] = [
    (
        &[
            "cannot contain secrets",
            "push protection",
            "secret-scanning",
        ],
        Snag::Secret,
    ),
    (
        &["gh001", "file size limit", "large files detected"],
        Snag::TooLarge,
    ),
    (
        &[
            "protected branch",
            "gh006",
            "gh013",
            "repository rule violations",
        ],
        Snag::Protected,
    ),
    (
        &["(fetch first)", "(non-fast-forward)", "(stale info)"],
        Snag::Behind,
    ),
    (&["host key verification failed"], Snag::StrangeServer),
    (
        &[
            "could not resolve host",
            "failed to connect to",
            "couldn't connect to server",
            "connection refused",
            "connection timed out",
            "operation timed out",
            "network is unreachable",
            "no route to host",
        ],
        Snag::Offline,
    ),
    (
        &[
            "could not read username",
            "could not read password",
            "authentication failed",
            "invalid username or",
            "terminal prompts disabled",
            "permission denied (publickey",
        ],
        Snag::SignIn,
    ),
    (
        &[
            "repository not found",
            "does not appear to be a git repository",
            "' not found",
            "project you were looking for could not be found",
        ],
        Snag::NoSuchRepository,
    ),
    (
        &[
            "permission to ",
            "returned error: 403",
            "write access to repository not granted",
            "not allowed to push",
        ],
        Snag::NoAccess,
    ),
    (&["[remote rejected]", "hook declined"], Snag::ServerRefused),
];

pub fn snag(error: &GitError, root: &Path) -> Snag {
    match error {
        GitError::Command { args, stderr } => refused(args, stderr, root),
        GitError::TimedOut(_) => Snag::NoAnswer,
        GitError::CommitStopped(_) => Snag::CheckTooLong,
        GitError::MergeStopped(_) => Snag::MergeTooLong,
        GitError::Unfinished(begun) => Snag::Unfinished(*begun),
        GitError::NoRemote => Snag::NoRemote,
        GitError::Detached => Snag::NoBranch,
        GitError::Stale => Snag::Changed,
        GitError::Conflicted(_) => Snag::Conflicted,
        GitError::NothingToCommit => Snag::NothingToCommit,
        GitError::EmptyMessage => Snag::NoMessage,
        GitError::NotARepository(_) => Snag::NoRepository,
        GitError::Io(error) => match error.kind() {
            ErrorKind::NotFound if root.is_dir() => Snag::NoGit,
            ErrorKind::StorageFull => Snag::DiskFull,
            ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => Snag::MayNotWrite,
            _ => Snag::Unknown,
        },
        _ => Snag::Unknown,
    }
}

fn refused(args: &[String], stderr: &str, root: &Path) -> Snag {
    let said = stderr.to_lowercase();
    let known = |signs: &[Signs]| {
        signs
            .iter()
            .find(|(words, _)| words.iter().any(|word| said.contains(word)))
            .map(|(_, snag)| *snag)
    };
    if let Some(found) = known(&ANYWHERE) {
        return found;
    }
    let act = args.first().map(String::as_str).unwrap_or_default();
    let talks = matches!(act, "push" | "fetch");
    if let Some(found) = known(&FROM_THE_SERVER).filter(|_| talks) {
        return found;
    }
    let file_closed =
        said.contains("permission denied") || said.contains("operation not permitted");
    match act {
        "push" if has_hook(root, &["pre-push"]) => Snag::PushCheck,
        "commit" if has_hook(root, &["pre-commit", "commit-msg", "prepare-commit-msg"]) => {
            Snag::CommitCheck
        }
        _ if file_closed => Snag::MayNotWrite,
        _ => Snag::Unknown,
    }
}

fn has_hook(root: &Path, names: &[&str]) -> bool {
    let Ok(folder) = hooks_folder(root) else {
        return false;
    };
    names.iter().any(|name| is_runnable(&folder.join(name)))
}

fn hooks_folder(root: &Path) -> Result<PathBuf, GitError> {
    let root = repo::worktree(root)?;
    let folder = Git::at(&root).text(&["rev-parse", "--git-path", "hooks"])?;
    Ok(root.join(folder))
}

#[cfg(unix)]
fn is_runnable(hook: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    hook.metadata()
        .is_ok_and(|found| found.is_file() && found.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_runnable(hook: &Path) -> bool {
    hook.is_file()
}

#[cfg(test)]
mod tests {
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
}
