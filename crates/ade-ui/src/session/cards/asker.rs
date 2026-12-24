use ade_core::TraceEvent;
use ade_core::asked::revealed;

const SUBAGENT: &str = "A subagent";

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Asker {
    pub(super) name: String,
    pub(super) kind: Option<String>,
    pub(super) task: Option<String>,
}

impl Asker {
    pub(super) fn of(
        event: &TraceEvent,
        main: &str,
        launch: Option<&TraceEvent>,
        short: Option<String>,
    ) -> Self {
        match event.subagent() {
            Some(kind) => Self {
                name: short
                    .map(|short| revealed(&short).into_owned())
                    .filter(|short| !short.eq_ignore_ascii_case(main))
                    .unwrap_or_else(|| SUBAGENT.to_owned()),
                kind: Some(kind.to_owned()),
                task: launch.map(|launch| launch.summary.clone()),
            },
            None => Self {
                name: main.to_owned(),
                kind: None,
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
            let Asker { name, kind, task } = Asker::of(event, "Claude Code", launch, None);
            [Some(name), kind, task].map(Option::unwrap_or_default)
        };
        assert_eq!(asker(&own, None), ["Claude Code", "", ""]);
        assert_eq!(
            asker(&theirs, Some(&launch)),
            ["A subagent", "Explore", "Add the sub function"]
        );
        assert_eq!(asker(&lost, None), ["A subagent", "Explore", ""]);
        let called = |name: &str| Asker::of(&theirs, "Claude Code", None, Some(name.into())).name;
        assert_eq!(called("Explorer 2"), "Explorer 2");
        assert_eq!(
            called("claude code"),
            "A subagent",
            "it is not the main one"
        );
        assert_eq!(called("a\u{202E}b"), "a⟨U+202E⟩b");
    }
}
