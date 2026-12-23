use std::collections::HashMap;

use ade_core::{GitCommand, Proof, SessionId};
use ade_git::{CommitId, History};

pub(crate) type Makers = HashMap<CommitId, SessionId>;

pub(super) fn makers(
    history: &History,
    commands: &[GitCommand],
    kept: &[(String, SessionId)],
) -> Makers {
    let mut by_time: Vec<(i64, usize)> = history
        .commits()
        .iter()
        .enumerate()
        .map(|(at, commit)| (commit.seconds, at))
        .collect();
    by_time.sort_unstable();
    let mut proven: HashMap<CommitId, (Proof, Option<SessionId>)> = HashMap::new();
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

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeDelta, Utc};

    use super::*;
    use crate::commits::sample::told;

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
        let history = told(&[("feat: totals", 1_000), ("fix: header", 2_000)]);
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
