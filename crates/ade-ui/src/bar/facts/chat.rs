use ade_core::forge::Stands;
use ade_core::{ContextUsage, DiffStat, SessionId, TaskSession};
use ade_words as say;

use super::session_of_the_line;
use crate::cockpit::{Cockpit, GitView, RunState};
use crate::evidence::{Checked, parted};
use crate::forge::{PrLine, PrMood, name_of};
use crate::format;
use crate::signal::{self, Around};
use ade_core::time;
use gpui_kit::App;

const LONGEST_SENTENCE: usize = 24;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chat {
    pub id: SessionId,
    pub branch: Option<Branch>,
    pub changes: Option<DiffStat>,
    pub checks: Option<Checks>,
    pub pr: Option<Pr>,
    pub context: Option<Context>,
    pub port: Option<Port>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Branch {
    pub name: String,
    pub ahead: u32,
    pub behind: u32,
    pub stands: Server,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Server {
    #[default]
    Nowhere,
    WithoutIt,
    HasIt,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checks {
    pub stand: Checked,
    pub sentence: Option<String>,
    pub line: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pr {
    pub name: String,
    pub line: String,
    pub tip: String,
    pub stands: Fares,
    pub tells_checks: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fares {
    Broken,
    Asked,
    Ready,
    Calm,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub percent: u8,
    pub tokens: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    pub number: u16,
    pub place: String,
}

fn first_sentence(line: &str) -> Option<String> {
    let (first, _) = parted(line);
    (first.chars().count() <= LONGEST_SENTENCE).then_some(first)
}

impl Branch {
    fn of(git: &GitView) -> Self {
        let there = &git.snapshot;
        Self {
            name: git.branch_label(),
            ahead: there.ahead,
            behind: there.behind,
            stands: match (&there.upstream, git.remote) {
                (Some(_), _) => Server::HasIt,
                (None, true) => Server::WithoutIt,
                (None, false) => Server::Nowhere,
            },
        }
    }
}

impl Checks {
    fn of(session: &TaskSession, cockpit: &Cockpit) -> Option<Self> {
        let around = Around::of(session, cockpit);
        let stand = signal::came_of_the_turn(session, &around)?;
        let judged = signal::judged(&around).filter(|judged| judged.decides(session.gate_status));
        let line = judged.map(|judged| judged.evidence.line.clone());
        Some(Self {
            stand,
            sentence: line.as_deref().and_then(first_sentence),
            line,
        })
    }
}

impl Pr {
    fn of(session: &TaskSession, cockpit: &Cockpit) -> Option<Self> {
        let followed = cockpit.pr_of(session.id)?;
        let head = cockpit.git_of(session);
        let head = head.and_then(|git| git.snapshot.head.as_deref());
        let told = PrLine::of(followed, time::now()).filter(|told| told.is_about(head))?;
        let name = name_of(&told.id);
        let seen = followed.seen.as_ref().filter(|_| !told.is_dim());
        let stands = seen.map(|pr| pr.stands());
        let tells_checks = seen.is_some_and(|pr| !pr.is_over() && !pr.checks.is_empty());
        let line = match &stands {
            Some(Stands::Failed(checks)) => say::pr::failed(&name, checks.len()),
            Some(Stands::ChangesAsked(_)) => say::pr::changes_asked(&name),
            Some(_) => told.line.clone(),
            None => name.clone(),
        };
        let mood = PrMood::told_by(followed);
        Some(Self {
            line,
            tip: [Some(told.line), told.under, told.as_of]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("\n"),
            stands: match (&stands, mood) {
                (Some(Stands::Failed(_) | Stands::Conflicts), _) => Fares::Broken,
                (Some(Stands::ChangesAsked(_)), _) => Fares::Asked,
                (Some(_), Some(PrMood::Ready)) => Fares::Ready,
                _ => Fares::Calm,
            },
            tells_checks,
            name,
        })
    }
}

impl From<ContextUsage> for Context {
    fn from(context: ContextUsage) -> Self {
        Self {
            percent: context.percent(),
            tokens: say::session::tokens_of(
                format::tokens(context.used_tokens),
                format::tokens(context.window_tokens),
            ),
        }
    }
}

impl Chat {
    pub fn untold(id: SessionId) -> Self {
        Self {
            id,
            branch: None,
            changes: None,
            checks: None,
            pr: None,
            context: None,
            port: None,
        }
    }

    pub(super) fn of(cockpit: &Cockpit, cx: &App) -> Option<Self> {
        let session = cockpit.state().session(session_of_the_line(cockpit)?)?;
        let git = cockpit.git_of(session);
        let changes = git.map(|git| git.stat());
        let runs = matches!(cockpit.run_state(session.id, cx), RunState::Running(_));
        let port = runs.then(|| cockpit.door_of_the_page(session.id)).flatten();
        Some(Self {
            id: session.id,
            branch: git.map(|git| Branch::of(git)),
            changes: changes.filter(|changes| changes.files > 0),
            checks: Checks::of(session, cockpit),
            pr: Pr::of(session, cockpit),
            context: session.context.map(Context::from),
            port: port.map(|(host, number)| Port {
                number,
                place: format!("{host}:{number}"),
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cell_takes_the_first_sentence_when_it_is_short() {
        let of = |line| first_sentence(line);
        assert_eq!(
            of("Tests passed. Nothing changed since.").as_deref(),
            Some("Tests passed")
        );
        assert_eq!(of("Тесты не прошли.").as_deref(), Some("Тесты не прошли"));
        assert_eq!(of("Integration, smoke and unit tests failed."), None);
    }
}
