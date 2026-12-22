use ade_core::TraceEvent;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Asker {
    pub(super) name: String,
    pub(super) task: Option<String>,
}

impl Asker {
    pub(super) fn of(event: &TraceEvent, main: &str, launch: Option<&TraceEvent>) -> Self {
        match event.subagent() {
            Some(kind) => Self {
                name: format!("Subagent {kind}"),
                task: launch.map(|launch| launch.summary.clone()),
            },
            None => Self {
                name: main.to_owned(),
                task: None,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ade_core::{EventId, SessionId, Stage, TraceKind};

    #[test]
    fn a_card_says_which_subagent_asks() {
        let session = SessionId::new();
        let row = |agent: &str, kind, summary: &str| {
            TraceEvent::new(session, Stage::Direct, agent, kind, summary)
        };
        let launch = row("claude", TraceKind::Subagent, "Add the sub function");
        let own = row("claude", TraceKind::Permission, "Bash");
        let theirs = row("Explore", TraceKind::Permission, "Bash").with_parent(launch.id);
        let lost = row("Explore", TraceKind::Permission, "Bash").with_parent(EventId::new());
        let asker = |event: &TraceEvent, launch| {
            let Asker { name, task } = Asker::of(event, "Claude Code", launch);
            (name, task.unwrap_or_default())
        };
        assert_eq!(asker(&own, None), ("Claude Code".to_owned(), String::new()));
        assert_eq!(
            asker(&theirs, Some(&launch)),
            (
                "Subagent Explore".to_owned(),
                "Add the sub function".to_owned()
            )
        );
        assert_eq!(
            asker(&lost, None),
            ("Subagent Explore".to_owned(), String::new())
        );
    }
}
