use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::Path;
use std::sync::Arc;

use ade_core::{Claim, GitCommand, ProjectId, SessionId, StoreError};
use ade_git::{CommitId, Log};
use gpui_kit::{AppContext as _, Context};

use super::chronicle::Chronicle;
use super::demo_story::{Since, story_of};
use super::server::Server;

pub(crate) type Makers = HashMap<CommitId, SessionId>;

#[derive(Default)]
pub(super) struct Known {
    commands: Vec<GitCommand>,
    kept: Vec<(String, SessionId)>,
    pub(super) on_github: bool,
    pub(super) server: Server,
}

fn makers(history: &Log, commands: &[GitCommand], kept: &[(String, SessionId)]) -> Makers {
    let mut by_time: Vec<(i64, usize)> = history
        .commits()
        .iter()
        .enumerate()
        .map(|(at, commit)| (commit.seconds, at))
        .collect();
    by_time.sort_unstable();
    let mut proven: HashMap<CommitId, (Claim, Option<SessionId>)> = HashMap::new();
    for command in commands {
        let (from, to) = command.window();
        let first = by_time.partition_point(|(seconds, _)| *seconds < from.timestamp());
        let near = by_time[first..]
            .iter()
            .take_while(|(seconds, _)| *seconds <= to.timestamp());
        for commit in near.filter_map(|(_, at)| history.commit(*at)) {
            let hash = commit.id.to_string();
            let Some(proof) = command.made(&hash, &commit.subject, commit.at()) else {
                continue;
            };
            let known = proven
                .entry(commit.id)
                .or_insert((proof, Some(command.session)));
            if proof > known.0 {
                *known = (proof, Some(command.session));
            } else if proof == known.0 && known.1 != Some(command.session) {
                known.1 = None;
            }
        }
    }
    let mut makers: Makers = proven
        .into_iter()
        .filter_map(|(id, (_, session))| Some((id, session?)))
        .collect();
    let kept = kept
        .iter()
        .filter_map(|(hash, session)| Some((CommitId::parse(hash)?, *session)));
    makers.extend(kept.filter(|(id, _)| history.place_of(*id).is_some()));
    makers
}

impl Chronicle {
    pub(super) fn tell_the_demo(
        &mut self,
        project: ProjectId,
        root: &Path,
        cx: &mut Context<Self>,
    ) {
        let name = root.file_name().and_then(OsStr::to_str).unwrap_or_default();
        let cockpit = self.cockpit.read(cx);
        let since = Since {
            made: cockpit.pretended_commits().last(),
            is_merged: cockpit.has_pretended_a_merge(),
        };
        let story = story_of(name, since);
        self.show(project, story.log, cx);
        let agent = SessionId::new();
        let kept = story.by_agents.iter().map(|id| (id.to_string(), agent));
        let known = Known {
            kept: kept.collect(),
            server: Server::GITHUB,
            ..Known::default()
        };
        if let Some(book) = self.book_mut(project) {
            book.known = Arc::new(known);
        }
        self.find_makers(project, cx);
    }

    pub(super) fn hears_the_demo(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let merges = usize::from(cockpit.has_pretended_a_merge());
        let made = cockpit.pretended_commits().count() + merges;
        if std::mem::replace(&mut self.pretended, made) == made {
            return;
        }
        if let Some(root) = self.root_of(project, cx) {
            self.tell_the_demo(project, &root, cx);
        }
    }

    pub(super) fn learn(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(root) = self.root_of(project, cx) else {
            return;
        };
        let store = self.cockpit.read(cx).kept_history();
        let read = cx.background_spawn(async move {
            let on_github = ade_git::home_page(&root).is_some();
            let server = ade_git::origin_address(&root);
            let server = server.map_or_else(Server::default, |address| Server::at(&address));
            let (commands, kept) = match store {
                Some(store) => (store.git_commands(project)?, store.commits_made(project)?),
                None => Default::default(),
            };
            Ok::<_, StoreError>(Known {
                commands,
                kept,
                on_github,
                server,
            })
        });
        cx.spawn(async move |this, cx| {
            let known = read.await;
            this.update(cx, |this, cx| match known {
                Ok(known) => {
                    if let Some(book) = this.book_mut(project) {
                        book.known = Arc::new(known);
                        cx.notify();
                    }
                    this.find_makers(project, cx);
                }
                Err(error) => tracing::warn!(%error, "who made the commits is not known"),
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn hear(&mut self, cx: &mut Context<Self>) {
        let heard = self.cockpit.read(cx).commits_heard();
        if heard == self.heard {
            return;
        }
        self.heard = heard;
        let projects: Vec<ProjectId> = self.books.iter().map(|book| book.project).collect();
        for project in projects {
            self.find_makers(project, cx);
        }
    }

    pub(super) fn find_makers(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let Some(history) = self.log_of(project) else {
            return;
        };
        let Some(known) = self.book(project).map(|book| Arc::clone(&book.known)) else {
            return;
        };
        let read = Arc::clone(&history);
        let (commands, kept) = self.cockpit.read(cx).commits_told();
        let found = cx.background_spawn(async move {
            let commands = [known.commands.as_slice(), &commands].concat();
            let kept = [known.kept.as_slice(), &kept].concat();
            makers(&history, &commands, &kept)
        });
        cx.spawn(async move |this, cx| {
            let found = found.await;
            this.update(cx, |this, cx| {
                let is_the_same = |log: &Arc<Log>| Arc::ptr_eq(log, &read);
                let book = this.book_mut(project);
                let book = book.filter(|book| book.log.as_ref().is_some_and(is_the_same));
                if let Some(book) = book.filter(|book| *book.makers != found) {
                    book.makers = Arc::new(found);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeDelta, Utc};

    use super::*;
    use crate::commits::sample::line;

    fn at(seconds: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(seconds, 0).unwrap_or_default()
    }

    fn command(session: SessionId, command: &str, said: &str, seconds: i64) -> GitCommand {
        GitCommand {
            session,
            command: command.to_owned(),
            said: said.to_owned(),
            from: at(seconds),
            to: at(seconds) + TimeDelta::seconds(1),
        }
    }

    #[test]
    fn a_commit_belongs_to_the_session_that_proved_it() {
        let history = line(&[("feat: totals", 1_000), ("fix: header", 2_000)]);
        let (one, other) = (SessionId::new(), SessionId::new());
        let id = |at: usize| history.commit(at).map(|commit| commit.id);
        let line = "git commit -m 'fix: header'";
        let hash = history.commit(0).map(|commit| commit.id.short());
        let said = format!("[main {}] fix: header", hash.unwrap_or_default());

        let named = makers(&history, &[command(one, line, "", 2_000)], &[]);
        assert_eq!(id(0).and_then(|id| named.get(&id)), Some(&one));
        assert_eq!(named.len(), 1);

        let both = [
            command(one, line, "", 2_000),
            command(other, line, "", 2_000),
        ];
        assert!(makers(&history, &both, &[]).is_empty(), "two said the same");

        let told = [
            command(one, line, "", 2_000),
            command(other, line, &said, 2_000),
        ];
        let told = makers(&history, &told, &[]);
        assert_eq!(id(0).and_then(|id| told.get(&id)), Some(&other));

        let kept = id(1).map(|id| (id.to_string(), one));
        let kept = makers(&history, &[], kept.as_slice());
        assert_eq!(id(1).and_then(|id| kept.get(&id)), Some(&one));
        let gone = ("ab".repeat(20), one);
        assert!(makers(&history, &[], &[gone]).is_empty());
    }
}
