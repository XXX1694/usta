mod around;
pub(super) mod asks;
mod names;

use std::path::PathBuf;

use ade_core::SessionId;
use ade_git::{GitError, Halfway, Snag, snag};
use ade_words as say;
use gpui_kit::assets::IconName;

use self::around::Around;
pub(crate) use self::asks::resolve_the_merge;
use self::asks::*;
use self::names::{name_of, names_nobody};
use super::trusting::about_commands;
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

pub(crate) fn about_git(error: &GitError, doing: &Doing) -> Fault {
    let snag = snag(error, &doing.root);
    let around = Around::of(snag, error, &doing.root);
    let fault = about_snag(snag, doing, around)
        .said(raw(error))
        .passing(ade_git::passing(error, &doing.root));
    match names_nobody(snag) {
        true => fault,
        false => fault.shows_the_work(),
    }
}

pub(crate) fn leads_nowhere(fault: &Fault) -> bool {
    [Snag::NoSuchRepository, Snag::Offline]
        .into_iter()
        .any(|snag| fault.name == name_of(snag))
}

pub(crate) fn about_an_address(address: String, session: SessionId, stopped: Fault) -> Fault {
    let (headline, advice): (Said, Said) = if stopped.name == name_of(Snag::Offline) {
        (
            say::fault::there_is_no_way,
            say::fault::look_for_typing_mistake,
        )
    } else {
        (
            say::fault::there_is_no_repository,
            say::fault::look_for_typing_mistake_or,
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

type Said = fn() -> &'static str;

pub(super) fn called(begun: Halfway) -> &'static str {
    match begun {
        Halfway::Merge => say::fault::merge(),
        Halfway::Rebase => say::fault::rebase(),
        Halfway::CherryPick => say::fault::cherry_pick(),
        Halfway::Revert => say::fault::revert(),
        Halfway::Bisect => say::fault::bisect(),
        Halfway::Patches => say::fault::patches(),
    }
}

fn about_snag(snag: Snag, doing: &Doing, around: Around) -> Fault {
    let page = around.page.clone().map(Mend::OpenPage);
    let fault =
        |sign, headline: Said, advice: Said| Fault::new(name_of(snag), sign, headline, advice);
    match snag {
        Snag::NoGit => fault(
            IconName::GitBranch,
            say::fault::git_is_not_on,
            say::fault::it_keeps_history_of,
        )
        .mended_by(Mend::Run(Errand::InstallGit)),
        Snag::LicenceWaits => fault(
            IconName::FileText,
            say::fault::apples_developer_tools_wait,
            say::fault::read_their_licence_and,
        )
        .mended_by(Mend::Run(Errand::AcceptLicence)),
        Snag::Behind => fault(
            IconName::GitPullRequestArrow,
            say::fault::server_has_commits_you,
            say::fault::somebody_pushed_to_this,
        )
        .maybe(doing.gets_them()),
        Snag::SignIn if around.signs_in.is_some() => fault(
            IconName::KeyRound,
            say::fault::server_does_not_know,
            say::fault::github_takes_no_password,
        )
        .maybe(around.signs_in),
        Snag::SignIn => fault(
            IconName::KeyRound,
            say::fault::server_does_not_know,
            say::fault::push_once_in_terminal,
        )
        .maybe(doing.pushes_by_hand())
        .maybe_also(around.corrects_if_new(doing)),
        Snag::NoAccess => fault(
            IconName::Lock,
            say::fault::you_may_not_push,
            say::fault::ask_its_owner_for,
        )
        .maybe(page.or(doing.pushes_by_hand()))
        .maybe_also(around.corrects(doing)),
        Snag::NoSuchRepository => fault(
            IconName::SearchX,
            say::fault::server_has_no_such,
            say::fault::it_was_moved_or,
        )
        .maybe(around.corrects(doing))
        .maybe_also(page),
        Snag::Offline => fault(
            IconName::WifiOff,
            say::fault::no_connection_to_server,
            say::fault::check_internet_or_vpn,
        )
        .maybe(doing.again())
        .maybe_also(around.corrects_if_new(doing)),
        Snag::PushTooLong => fault(
            IconName::Hourglass,
            say::fault::push_took_longer_than,
            say::fault::large_upload_or_check,
        )
        .maybe(doing.pushes_by_hand()),
        Snag::FetchTooLong => fault(
            IconName::Hourglass,
            say::fault::commits_did_not_come,
            say::fault::they_may_be_many,
        )
        .maybe(doing.session.map(Mend::FetchInTerminal)),
        Snag::StrangeServer => fault(
            IconName::ShieldQuestionMark,
            say::fault::this_mac_meets_server,
            say::fault::push_once_in_terminal_and,
        )
        .maybe(doing.pushes_by_hand())
        .maybe_also(around.corrects_if_new(doing)),
        Snag::Protected => fault(
            IconName::ShieldAlert,
            say::fault::server_protects_this_branch,
            say::fault::its_rules_want_another,
        )
        .maybe(doing.asks(MOVE_TO_A_BRANCH.to_owned())),
        Snag::ServerRefused => fault(
            IconName::Ban,
            say::fault::server_did_not_take,
            say::fault::it_has_rules_of,
        )
        .maybe(doing.asks(FOLLOW_THE_SERVER.to_owned())),
        Snag::TooLarge => fault(
            IconName::Weight,
            say::fault::file_is_too_large,
            say::fault::github_takes_files_up,
        )
        .maybe(doing.asks(TAKE_OUT_THE_LARGE.to_owned())),
        Snag::Secret => fault(
            IconName::KeyRound,
            say::fault::commits_hold_password_or,
            say::fault::server_stopped_them_take,
        )
        .maybe(doing.asks(TAKE_OUT_THE_SECRET.to_owned())),
        Snag::CommitCheck => fault(
            IconName::ClipboardX,
            say::fault::check_of_this_project,
            say::fault::nothing_was_committed_your,
        )
        .maybe(doing.asks(REPAIR_THE_CHECK.to_owned()))
        .maybe_also(doing.again()),
        Snag::PushCheck => fault(
            IconName::ClipboardX,
            say::fault::check_of_this_project_stopped,
            say::fault::nothing_was_sent_your,
        )
        .maybe(doing.asks(REPAIR_THE_PUSH_CHECK.to_owned()))
        .maybe_also(doing.again()),
        Snag::CheckTooLong => fault(
            IconName::Hourglass,
            say::fault::check_before_commit_never,
            say::fault::usta_stopped_it_after,
        )
        .maybe(doing.again()),
        Snag::MergeTooLong => fault(
            IconName::Hourglass,
            say::fault::joining_two_sides_never,
            say::fault::usta_stopped_it_after_ten,
        )
        .maybe(doing.asks(FIND_WHAT_HANGS.to_owned()))
        .maybe_also(doing.again()),
        Snag::MergeStands => fault(
            IconName::GitMerge,
            say::fault::merge_stands_but_it,
            say::fault::check_stopped_it_while,
        )
        .maybe(doing.asks(there(FINISH_OURS, &doing.root))),
        Snag::Disturbed => fault(
            IconName::UsersRound,
            say::fault::somebody_else_worked_here,
            say::fault::usta_stepped_back_and,
        )
        .maybe(doing.again()),
        Snag::DisturbedWhileHidden => fault(
            IconName::UsersRound,
            say::fault::edits_wait_in_the_stash,
            say::fault::a_check_put_them_aside,
        )
        .maybe(doing.again()),
        Snag::WentOn => fault(
            IconName::UsersRound,
            say::fault::merge_is_made_and,
            say::fault::nothing_was_pushed_look,
        )
        .maybe(doing.asks(there(TELL_WHAT_IS_LEFT, &doing.root))),
        Snag::MergePartlyThere => fault(
            IconName::GitMerge,
            say::fault::part_of_stopped_merge,
            say::fault::nothing_was_thrown_away,
        )
        .maybe(doing.asks(there(TELL_WHAT_IS_LEFT, &doing.root))),
        Snag::PrivateInTheWay => fault(
            IconName::FileLock,
            say::fault::server_brings_file_you,
            say::fault::yours_is_only_on,
        )
        .mended_by(Mend::Reveal(
            around.private.unwrap_or_else(|| doing.root.clone()),
        ))
        .maybe_also(doing.again()),
        Snag::Unfinished(begun) => Fault::new(
            name_of(snag),
            IconName::GitMerge,
            move || say::fault::not_finished_here(called(begun)),
            say::fault::you_or_agent_began,
        )
        .maybe(doing.asks(asks::to_finish(begun)))
        .maybe_also(doing.again()),
        Snag::NoIdentity => fault(
            IconName::UserRound,
            say::fault::git_does_not_know,
            match around.is_for_one_project {
                true => say::fault::every_commit_says_who,
                false => say::fault::every_commit_says_who_made,
            },
        )
        .maybe(doing.introduces()),
        Snag::Signing => fault(
            IconName::PenLine,
            say::fault::commit_could_not_be,
            say::fault::this_project_signs_with,
        )
        .maybe(doing.again()),
        Snag::DiskFull => fault(
            IconName::HardDrive,
            say::fault::there_is_no_room,
            say::fault::free_some_space_your,
        )
        .mended_by(Mend::OpenPane(Pane::Storage))
        .maybe_also(doing.again()),
        Snag::Busy => fault(
            IconName::Hourglass,
            say::fault::something_else_works_with,
            say::fault::wait_until_it_is,
        )
        .maybe(doing.again()),
        Snag::MayNotWrite => fault(
            IconName::FolderLock,
            say::fault::git_may_not_write,
            say::fault::in_finder_choose_get,
        )
        .mended_by(Mend::Reveal(doing.root.clone()))
        .maybe_also(doing.again()),
        Snag::ForeignOwner => fault(
            IconName::UserX,
            say::fault::this_folder_belongs_to,
            say::fault::git_leaves_such_folders,
        )
        .mended_by(Mend::Run(Errand::TrustFolder(
            around.untrusted.unwrap_or_else(|| doing.root.clone()),
        ))),
        Snag::Untrusted => about_commands(name_of(snag), &doing.root, &around.brings),
        Snag::EditsInTheWay => fault(
            IconName::PencilLine,
            say::fault::your_uncommitted_changes_are,
            say::fault::new_commits_touch_same,
        ),
        Snag::Unrelated => fault(
            IconName::GitFork,
            say::fault::server_holds_different_project,
            say::fault::two_histories_have_nothing,
        )
        .maybe(around.corrects(doing))
        .maybe_also(page),
        Snag::FirstCommit => fault(
            IconName::GitMerge,
            say::fault::server_has_first_commit,
            say::fault::only_starting_files_like,
        )
        .maybe(doing.joins_them())
        .maybe_also(around.corrects(doing)),
        Snag::Changed => fault(
            IconName::RefreshCw,
            say::fault::file_changed_in_meantime,
            say::fault::nothing_was_touched_list,
        ),
        Snag::Conflicted => fault(
            IconName::GitMerge,
            say::fault::this_file_holds_two,
            say::fault::merge_left_both_in,
        )
        .maybe(doing.asks(resolve_the_merge())),
        Snag::NoRemote => fault(
            IconName::CloudUpload,
            say::fault::this_project_has_no,
            say::fault::make_empty_repository_on,
        )
        .maybe(doing.session.map(|session| Mend::AddServer(session, None))),
        Snag::NoBranch => fault(
            IconName::GitBranch,
            say::fault::you_are_looking_at,
            say::fault::new_commits_need_branch,
        )
        .maybe(doing.asks(MAKE_A_BRANCH.to_owned())),
        Snag::NothingToCommit => fault(
            IconName::Check,
            say::fault::there_is_nothing_to,
            say::fault::every_change_is_committed,
        )
        .quiet(),
        Snag::NoMessage => fault(
            IconName::PencilLine,
            say::fault::commit_needs_message,
            say::fault::say_in_one_line,
        ),
        Snag::NoRepository => fault(
            IconName::FolderX,
            say::fault::git_does_not_find,
            say::fault::its_folder_or_hidden,
        )
        .mended_by(Mend::Reveal(doing.root.clone())),
        Snag::Unknown => fault(
            IconName::TriangleAlert,
            say::fault::git_stopped_and_usta,
            say::fault::details_have_its_own,
        )
        .maybe(doing.asks(EXPLAIN_GIT.to_owned()))
        .maybe_also(doing.again()),
    }
}

#[cfg(test)]
mod tests;
