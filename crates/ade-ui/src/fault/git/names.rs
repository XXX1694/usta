use ade_git::Snag;

pub(super) fn name_of(snag: Snag) -> &'static str {
    match snag {
        Snag::NoGit => "git-missing",
        Snag::LicenceWaits => "licence-waits",
        Snag::Behind => "push-behind",
        Snag::SignIn => "server-sign-in",
        Snag::NoAccess => "server-no-access",
        Snag::NoSuchRepository => "server-no-repository",
        Snag::Offline => "server-offline",
        Snag::PushTooLong => "push-too-long",
        Snag::FetchTooLong => "fetch-too-long",
        Snag::StrangeServer => "server-unknown-host",
        Snag::Protected => "branch-protected",
        Snag::ServerRefused => "server-refused",
        Snag::TooLarge => "file-too-large",
        Snag::Secret => "secret-in-commits",
        Snag::CommitCheck => "commit-hook",
        Snag::PushCheck => "push-hook",
        Snag::CheckTooLong => "commit-hook-too-long",
        Snag::MergeTooLong => "merge-too-long",
        Snag::MergeStands => "merge-stands",
        Snag::MergePartlyThere => "merge-partly-there",
        Snag::Disturbed => "merge-disturbed",
        Snag::DisturbedWhileHidden => "merge-disturbed-while-hidden",
        Snag::WentOn => "merge-went-on",
        Snag::PrivateInTheWay => "private-file-in-the-way",
        Snag::Unfinished(_) => "git-unfinished",
        Snag::NoIdentity => "git-identity",
        Snag::Signing => "commit-signing",
        Snag::DiskFull => "disk-full",
        Snag::Busy => "git-lock",
        Snag::MayNotWrite => "git-may-not-write",
        Snag::ForeignOwner => "git-foreign-owner",
        Snag::Untrusted => "git-untrusted",
        Snag::EditsInTheWay => "edits-in-the-way",
        Snag::Unrelated => "unrelated-histories",
        Snag::FirstCommit => "server-first-commit",
        Snag::Changed => "file-changed",
        Snag::Conflicted => "file-conflicted",
        Snag::NoRemote => "no-remote",
        Snag::NoBranch => "detached",
        Snag::NothingToCommit => "nothing-to-commit",
        Snag::NoMessage => "no-message",
        Snag::NoRepository => "no-repository",
        Snag::Unknown => "git-unknown",
    }
}

pub(super) fn names_nobody(snag: Snag) -> bool {
    matches!(
        snag,
        Snag::NoGit
            | Snag::LicenceWaits
            | Snag::Behind
            | Snag::SignIn
            | Snag::NoAccess
            | Snag::NoSuchRepository
            | Snag::Offline
            | Snag::PushTooLong
            | Snag::FetchTooLong
            | Snag::StrangeServer
            | Snag::Protected
            | Snag::MergeTooLong
            | Snag::Disturbed
            | Snag::DisturbedWhileHidden
            | Snag::WentOn
            | Snag::Unfinished(_)
            | Snag::Busy
            | Snag::NoRemote
            | Snag::NoBranch
            | Snag::NothingToCommit
            | Snag::NoMessage
    )
}

pub(crate) fn ran_out_of_time(name: &str) -> bool {
    [Snag::CheckTooLong, Snag::PushTooLong]
        .into_iter()
        .any(|snag| name == name_of(snag))
}
