use std::path::{Path, PathBuf};

use ade_core::SessionId;
use ade_git::{GitError, Snag, snag};
use gpui_kit::assets::IconName;

use super::{Errand, Fault, Mend, Pane};
use crate::cockpit::GitAction;

#[derive(Clone, Debug)]
pub(crate) struct Doing {
    pub(crate) root: PathBuf,
    pub(crate) session: Option<SessionId>,
    pub(crate) action: Option<GitAction>,
}

impl Doing {
    fn again(&self) -> Option<Mend> {
        let (session, action) = (self.session?, self.action.clone()?);
        Some(Mend::Again(session, action))
    }

    pub(super) fn asks(&self, words: String) -> Option<Mend> {
        self.session.map(|session| Mend::Ask(session, words))
    }

    fn gets_them(&self) -> Option<Mend> {
        let (session, action) = (self.session?, self.action.clone()?);
        Some(Mend::GetThem(session, Box::new(action)))
    }

    fn joins_them(&self) -> Option<Mend> {
        let (session, action) = (self.session?, self.action.clone()?);
        Some(Mend::JoinThem(session, Box::new(action)))
    }

    fn introduces(&self) -> Option<Mend> {
        let then = self.action.clone().map(Box::new);
        self.session.map(|session| Mend::Introduce(session, then))
    }

    fn pushes_by_hand(&self) -> Option<Mend> {
        self.session.map(Mend::PushInTerminal)
    }
}

#[derive(Clone, Debug, Default)]
struct Around {
    page: Option<String>,
    address: Option<String>,
    has_answered: bool,
    is_for_one_project: bool,
    untrusted: Option<PathBuf>,
}

impl Around {
    fn of(snag: Snag, error: &GitError, root: &Path) -> Self {
        let is_about_the_server = matches!(
            snag,
            Snag::NoAccess
                | Snag::NoSuchRepository
                | Snag::Unrelated
                | Snag::FirstCommit
                | Snag::SignIn
                | Snag::StrangeServer
                | Snag::Offline
        );
        Self {
            page: is_about_the_server
                .then(|| ade_git::home_page(root))
                .flatten(),
            address: is_about_the_server
                .then(|| ade_git::origin_address(root))
                .flatten(),
            has_answered: is_about_the_server && ade_git::has_met_origin(root),
            is_for_one_project: snag == Snag::NoIdentity && !ade_git::introduces_everywhere(root),
            untrusted: ade_git::untrusted_folder(error),
        }
    }

    fn corrects(&self, doing: &Doing) -> Option<Mend> {
        doing
            .session
            .map(|session| Mend::AddServer(session, self.address.clone()))
    }

    fn corrects_if_new(&self, doing: &Doing) -> Option<Mend> {
        self.corrects(doing).filter(|_| !self.has_answered)
    }
}

pub(crate) fn about_git(error: &GitError, doing: &Doing) -> Fault {
    let snag = snag(error, &doing.root);
    let around = Around::of(snag, error, &doing.root);
    let fault = about_snag(snag, doing, around)
        .said(raw(error))
        .passing(ade_git::passing(error, &doing.root));
    match snag {
        Snag::CommitCheck | Snag::PushCheck | Snag::Unknown => fault.shows_the_work(),
        _ => fault,
    }
}

pub(crate) fn leads_nowhere(fault: &Fault) -> bool {
    [Snag::NoSuchRepository, Snag::Offline]
        .into_iter()
        .any(|snag| fault.name == name_of(snag))
}

pub(crate) fn about_an_address(address: String, session: SessionId, stopped: Fault) -> Fault {
    let (headline, advice) = if stopped.name == name_of(Snag::Offline) {
        (
            "There is no way to this address",
            "It may have a typing mistake, or this Mac is offline. Usta did not keep it.",
        )
    } else {
        (
            "There is no repository at this address",
            "It may have a typing mistake, or your account does not see it. Usta did not keep it.",
        )
    };
    let raw = stopped.raw.unwrap_or_default();
    Fault::new("server-address", IconName::SearchX, headline, advice)
        .mended_by(Mend::AddServer(session, Some(address)))
        .said(raw)
}

fn raw(error: &GitError) -> String {
    match error {
        GitError::Command { args, stderr } => {
            let command = args.first().map_or("", String::as_str);
            format!("git {command}\n{stderr}")
        }
        other => other.to_string(),
    }
}

fn about_snag(snag: Snag, doing: &Doing, around: Around) -> Fault {
    let page = around.page.clone().map(Mend::OpenPage);
    let fault =
        |sign, headline: &str, advice: &str| Fault::new(name_of(snag), sign, headline, advice);
    match snag {
        Snag::NoGit => fault(
            IconName::GitBranch,
            "Git is not on this Mac yet",
            "It keeps the history of your files. Apple's installer brings it, for free.",
        )
        .mended_by(Mend::Run(Errand::InstallGit)),
        Snag::LicenceWaits => fault(
            IconName::FileText,
            "Apple's developer tools wait for a consent",
            "Read their licence and agree once, it asks for the password of this Mac.",
        )
        .mended_by(Mend::Run(Errand::AcceptLicence)),
        Snag::Behind => fault(
            IconName::GitPullRequestArrow,
            "The server has commits you do not have",
            "Somebody pushed to this branch before you. Get their commits, then yours go up.",
        )
        .maybe(doing.gets_them()),
        Snag::SignIn => fault(
            IconName::KeyRound,
            "The server does not know who you are",
            "Push once in the terminal and answer it there. This Mac remembers the answer.",
        )
        .maybe(doing.pushes_by_hand())
        .maybe_also(around.corrects_if_new(doing)),
        Snag::NoAccess => fault(
            IconName::Lock,
            "You may not push to this repository",
            "Ask its owner for access, or sign in with another account in the terminal.",
        )
        .maybe(page.or(doing.pushes_by_hand()))
        .maybe_also(around.corrects(doing)),
        Snag::NoSuchRepository => fault(
            IconName::SearchX,
            "The server has no such repository",
            "It was moved or deleted, or your account does not see it. Look at its page.",
        )
        .maybe(around.corrects(doing))
        .maybe_also(page),
        Snag::Offline => fault(
            IconName::WifiOff,
            "No connection to the server of this project",
            "Check the internet or the VPN. Your commits are safe on this Mac.",
        )
        .maybe(doing.again())
        .maybe_also(around.corrects_if_new(doing)),
        Snag::PushTooLong => fault(
            IconName::Hourglass,
            "The push took longer than two minutes",
            "A large upload or a check of this project can. In the terminal it has no limit.",
        )
        .maybe(doing.pushes_by_hand()),
        Snag::FetchTooLong => fault(
            IconName::Hourglass,
            "The commits did not come in two minutes",
            "They may be many, or the server is slow. In the terminal it has no limit.",
        )
        .maybe(doing.session.map(Mend::FetchInTerminal)),
        Snag::StrangeServer => fault(
            IconName::ShieldQuestionMark,
            "This Mac meets the server for the first time",
            "Push once in the terminal and answer yes, if the address is the one you know.",
        )
        .maybe(doing.pushes_by_hand())
        .maybe_also(around.corrects_if_new(doing)),
        Snag::Protected => fault(
            IconName::ShieldAlert,
            "The server protects this branch",
            "Its rules want another branch and a pull request. The agent can move the commits.",
        )
        .maybe(doing.asks(MOVE_TO_A_BRANCH.to_owned())),
        Snag::ServerRefused => fault(
            IconName::Ban,
            "The server did not take the commits",
            "It has rules of its own, Details have its words. The agent can follow them.",
        )
        .maybe(doing.asks(FOLLOW_THE_SERVER.to_owned())),
        Snag::TooLarge => fault(
            IconName::Weight,
            "A file is too large for the server",
            "GitHub takes files up to 100 MB. The agent can take it out of the commits.",
        )
        .maybe(doing.asks(TAKE_OUT_THE_LARGE.to_owned())),
        Snag::Secret => fault(
            IconName::KeyRound,
            "The commits hold a password or a key",
            "The server stopped them. Take it out, and make a new key if this one is in use.",
        )
        .maybe(doing.asks(TAKE_OUT_THE_SECRET.to_owned())),
        Snag::CommitCheck => fault(
            IconName::ClipboardX,
            "A check of this project stopped the commit",
            "Nothing was committed, your message is kept. The agent can repair what it found.",
        )
        .maybe(doing.asks(REPAIR_THE_CHECK.to_owned()))
        .maybe_also(doing.again()),
        Snag::PushCheck => fault(
            IconName::ClipboardX,
            "A check of this project stopped the push",
            "Nothing was sent, your commits are safe. The agent can repair what it found.",
        )
        .maybe(doing.asks(REPAIR_THE_PUSH_CHECK.to_owned()))
        .maybe_also(doing.again()),
        Snag::CheckTooLong => fault(
            IconName::Hourglass,
            "A check before the commit never ended",
            "Usta stopped it after ten minutes. Nothing was committed, your message is kept.",
        )
        .maybe(doing.again()),
        Snag::MergeTooLong => fault(
            IconName::Hourglass,
            "Joining the two sides never ended",
            "Usta stopped it after ten minutes and took it back. The agent can find what hangs.",
        )
        .maybe(doing.asks(FIND_WHAT_HANGS.to_owned()))
        .maybe_also(doing.again()),
        Snag::Unfinished(begun) => fault(
            IconName::GitMerge,
            &format!("A {begun} is not finished here"),
            "You or an agent began it, and Usta touched nothing. Finish it, then try again.",
        )
        .maybe(doing.asks(format!(
            "A {begun} is under way in this folder and not finished. {FINISH_IT}"
        )))
        .maybe_also(doing.again()),
        Snag::NoIdentity => fault(
            IconName::UserRound,
            "Git does not know your name yet",
            match around.is_for_one_project {
                true => "Every commit says who made it. Tell it for this project, others stay as they are.",
                false => "Every commit says who made it. Tell it once, for all projects of this Mac.",
            },
        )
        .maybe(doing.introduces()),
        Snag::Signing => fault(
            IconName::PenLine,
            "The commit could not be signed",
            "This project signs with your key, and the key did not answer. Unlock it first.",
        )
        .maybe(doing.again()),
        Snag::DiskFull => fault(
            IconName::HardDrive,
            "There is no room left on the disk",
            "Free some space. Your files are as they were.",
        )
        .mended_by(Mend::OpenPane(Pane::Storage))
        .maybe_also(doing.again()),
        Snag::Busy => fault(
            IconName::Hourglass,
            "Something else works with git here",
            "Wait until it is done. If nothing runs, Details name the file that was left behind.",
        )
        .maybe(doing.again()),
        Snag::MayNotWrite => fault(
            IconName::FolderLock,
            "Git may not write in this folder",
            "In Finder choose Get Info and allow yourself Read & Write.",
        )
        .mended_by(Mend::Reveal(doing.root.clone()))
        .maybe_also(doing.again()),
        Snag::ForeignOwner => fault(
            IconName::UserX,
            "This folder belongs to somebody else",
            "Git leaves such folders alone until you say that you trust this one.",
        )
        .mended_by(Mend::Run(Errand::TrustFolder(
            around.untrusted.unwrap_or_else(|| doing.root.clone()),
        ))),
        Snag::EditsInTheWay => fault(
            IconName::PencilLine,
            "Your uncommitted changes are in the way",
            "The new commits touch the same files. Commit yours, then get them again.",
        ),
        Snag::Unrelated => fault(
            IconName::GitFork,
            "The server holds a different project",
            "The two histories have nothing in common. Check the address of the repository.",
        )
        .maybe(around.corrects(doing))
        .maybe_also(page),
        Snag::FirstCommit => fault(
            IconName::GitMerge,
            "The server has a first commit of its own",
            "Only starting files like a README. Usta can join them with yours, nothing is lost.",
        )
        .maybe(doing.joins_them())
        .maybe_also(around.corrects(doing)),
        Snag::Changed => fault(
            IconName::RefreshCw,
            "The file changed in the meantime",
            "Nothing was touched. The list is fresh now, look again.",
        ),
        Snag::Conflicted => fault(
            IconName::GitMerge,
            "This file holds two versions at once",
            "A merge left both in it. Choose what stays, or let the agent bring them together.",
        )
        .maybe(doing.asks(RESOLVE_THE_MERGE.to_owned())),
        Snag::NoRemote => fault(
            IconName::CloudUpload,
            "This project has no server yet",
            "Make an empty repository on GitHub and give Usta its address.",
        )
        .maybe(doing.session.map(|session| Mend::AddServer(session, None))),
        Snag::NoBranch => fault(
            IconName::GitBranch,
            "You are looking at an old commit",
            "New commits need a branch. The agent can make one from here.",
        )
        .maybe(doing.asks(MAKE_A_BRANCH.to_owned())),
        Snag::NothingToCommit => fault(
            IconName::Check,
            "There is nothing to commit",
            "Every change is committed already.",
        )
        .quiet(),
        Snag::NoMessage => fault(
            IconName::PencilLine,
            "The commit needs a message",
            "Say in one line what changed.",
        ),
        Snag::NoRepository => fault(
            IconName::FolderX,
            "Git does not find this project any more",
            "Its folder or the hidden .git folder in it is gone.",
        )
        .mended_by(Mend::Reveal(doing.root.clone())),
        Snag::Unknown => fault(
            IconName::TriangleAlert,
            "Git stopped, and Usta does not know why",
            "Details have its own words. The agent may understand them.",
        )
        .maybe(doing.asks(EXPLAIN_GIT.to_owned()))
        .maybe_also(doing.again()),
    }
}

const MOVE_TO_A_BRANCH: &str = "The server refused my push because this branch is protected. Move my unpushed commits to a new branch with a fitting name and leave this branch as it is on the server. Do not force anything.";
const FOLLOW_THE_SERVER: &str = "The server refused my push. Run the push again to read its answer, tell me what its rule asks for, and change the unpushed commits so that it takes them. Do not force anything.";
const TAKE_OUT_THE_LARGE: &str = "The server refused my push because a file in the unpushed commits is too large. Find it, take it out of those commits, keep it on the disk and in .gitignore. Do not touch commits that are pushed already.";
const TAKE_OUT_THE_SECRET: &str = "The server refused my push because the unpushed commits hold a secret. Find it without printing it, take it out of those commits, move it to a file that git ignores and tell me which key to renew. Do not touch commits that are pushed already.";
const REPAIR_THE_CHECK: &str = "The commit was stopped by a git hook of this project. Run the hook, read what it says, repair the cause and tell me what you changed. Do not skip the hook and do not commit.";
const REPAIR_THE_PUSH_CHECK: &str = "The push was stopped by the pre-push hook of this project. Run the hook, read what it says, repair the cause and tell me what you changed. Do not skip the hook and do not push.";
const FIND_WHAT_HANGS: &str = "A git merge in this project did not end in ten minutes, so it was stopped and taken back. Find out what hangs, a git hook or the signing of commits, and tell me. Change nothing yet.";
const FINISH_IT: &str = "Look at git status and tell me in plain words what is left. Then finish it so that both sides keep their meaning, and run the checks. Throw nothing away and do not push.";
const RESOLVE_THE_MERGE: &str = "There are unresolved merge conflicts in this folder. Bring both sides together so that both changes keep their meaning, then run the checks and tell me what you decided.";
const MAKE_A_BRANCH: &str = "HEAD is detached here. Make a branch with a fitting name from this commit and switch to it, keep all uncommitted changes.";
const EXPLAIN_GIT: &str = "A git command failed in this project. Look at git status and at what is unusual in this repository, tell me in plain words what is wrong and what you suggest. Change nothing yet.";

fn name_of(snag: Snag) -> &'static str {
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
        Snag::Unfinished(_) => "git-unfinished",
        Snag::NoIdentity => "git-identity",
        Snag::Signing => "commit-signing",
        Snag::DiskFull => "disk-full",
        Snag::Busy => "git-lock",
        Snag::MayNotWrite => "git-may-not-write",
        Snag::ForeignOwner => "git-foreign-owner",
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

#[cfg(test)]
mod tests;
