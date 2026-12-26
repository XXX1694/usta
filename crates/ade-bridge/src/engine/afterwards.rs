use ade_core::{EventBus, PermissionDecision, QuestionAnswer, Settled, TraceEvent, TracePayload};
use serde_json::Value;

use super::Live;
use super::answers::{answered, decided, is_a_leave};
use super::asks::Ask;
use crate::agent::{Agent, Whose};
use crate::asked::PLAN_TOOL;
use crate::event::ToolCall;

const OF_A_SERVER: &str = "mcp__";
const ALONE_AT_WORK: [&str; 5] = ["Bash", "Edit", "Write", "MultiEdit", "NotebookEdit"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    Passed,
    Interrupted,
    Denied,
    Left,
}

type Written = (PermissionDecision, Option<Settled>);

fn written(event: &TraceEvent) -> Option<Written> {
    match &event.payload {
        TracePayload::Permission {
            decision: Some(decision),
            settled,
            ..
        } => Some((*decision, *settled)),
        _ => None,
    }
}

fn once_it_ran(said: Option<PermissionDecision>) -> Written {
    match said {
        Some(given) if is_a_leave(given) => (given, Some(Settled::Here)),
        Some(_) => (PermissionDecision::AllowOnce, Some(Settled::AgainstMine)),
        None => (PermissionDecision::AllowOnce, Some(Settled::Elsewhere)),
    }
}

const NOT_THERE: Written = (PermissionDecision::Deny, Some(Settled::Elsewhere));
const NOBODY_KNOWS: Written = (PermissionDecision::Cancelled, None);
const SOMEWHERE: Written = (PermissionDecision::Cancelled, Some(Settled::Elsewhere));

fn at_the_end(
    (event, tool): (&TraceEvent, &str),
    said: Option<PermissionDecision>,
    end: End,
) -> Option<Written> {
    let is_sent = event.settled_by() == Some(Settled::Sent);
    match (written(event), said, end) {
        (None, _, End::Denied) => Some(NOT_THERE),
        (None, _, End::Passed) if event.is_shown_elsewhere() => Some(SOMEWHERE),
        (None, ..) => Some(NOBODY_KNOWS),
        (Some(_), None, End::Denied) => Some(NOT_THERE),
        (Some(_), None, End::Passed) => (!tool.starts_with(OF_A_SERVER)).then_some(NOT_THERE),
        (Some(_), None, _) => None,
        (Some(_), Some(given), _) if !is_a_leave(given) => None,
        (Some(_), Some(_), End::Denied) => Some(NOT_THERE),
        (Some(_), Some(given), End::Interrupted) => Some((given, Some(Settled::Here))),
        (Some(_), Some(given), End::Passed) if tool.starts_with(OF_A_SERVER) => {
            Some((given, Some(Settled::Here)))
        }
        (Some(_), Some(_), End::Passed) => is_sent.then_some(NOT_THERE),
        (Some(_), Some(_), End::Left) => is_sent.then_some(NOBODY_KNOWS),
    }
}

fn corrects(event: &mut TraceEvent, now: Written, bus: &EventBus) {
    if written(event) != Some(now) {
        *event = decided(event, now.0, now.1);
        bus.publish_trace(event.clone());
    }
}

impl Live {
    pub(super) fn forgets_what_was_answered(&mut self, by: &Agent) {
        self.asks.retain(|ask| match ask {
            Ask::Permission { said, event, .. } => {
                let is_certain = event.settled_by() == Some(Settled::Here);
                ask.is_waiting() || ask.by() != by || said.is_none() || !is_certain
            }
            Ask::Questions { .. } => ask.is_waiting() || ask.by() != by,
        });
    }

    pub(super) fn it_ran(&mut self, by: &Agent, tool: &str, input: &Value, bus: &EventBus) {
        let found = self.asks.iter().rposition(|ask| {
            matches!(ask, Ask::Permission { by: asker, tool_name, tool_input, .. }
                if asker == by
                    && tool_name == tool
                    && (tool_input == input || tool == PLAN_TOOL))
        });
        let Some(mut ask) = found.map(|at| self.asks.remove(at)) else {
            return;
        };
        ask.let_go();
        if let Ask::Permission {
            mut event, said, ..
        } = ask
        {
            corrects(&mut event, once_it_ran(said), bus);
            self.resume();
        }
    }

    pub(super) fn moves_on(&mut self, by: &Agent, call: &ToolCall, bus: &EventBus) {
        let mut is_past = false;
        for ask in &mut self.asks {
            let Ask::Permission {
                by: asker,
                tool_name,
                tool_input,
                event,
                answer: None,
                in_terminal,
                said,
                ..
            } = ask
            else {
                continue;
            };
            let is_this = *tool_name == call.tool_name && *tool_input == call.tool_input;
            let is_alone = ALONE_AT_WORK.contains(&tool_name.as_str());
            let is_open = *in_terminal;
            let is_unproven = match said {
                Some(given) => is_a_leave(*given) && event.settled_by() == Some(Settled::Sent),
                None => true,
            };
            if asker != by || is_this || !(is_open || is_alone && is_unproven) {
                continue;
            }
            *in_terminal = false;
            is_past |= is_open;
            corrects(event, NOT_THERE, bus);
        }
        if is_past {
            self.resume();
        }
    }

    pub(super) fn were_answered_elsewhere(&mut self, bus: &EventBus) {
        for ask in &mut self.asks {
            match ask {
                Ask::Permission {
                    event, in_terminal, ..
                } if *in_terminal => {
                    *in_terminal = false;
                    corrects(event, SOMEWHERE, bus);
                }
                Ask::Questions {
                    items, in_terminal, ..
                } if *in_terminal => {
                    *in_terminal = false;
                    for item in items {
                        let how = Some(Settled::Elsewhere);
                        item.event = answered(&item.event, QuestionAnswer::Skipped, how);
                        bus.publish_trace(item.event.clone());
                    }
                }
                _ => {}
            }
        }
    }

    pub(super) fn cancel_asks(&mut self, whose: Whose<'_>, end: End, bus: &EventBus) {
        let (gone, kept): (Vec<Ask>, Vec<Ask>) = std::mem::take(&mut self.asks)
            .into_iter()
            .partition(|ask| whose.covers(ask.by()));
        self.asks = kept;
        let last = gone.len().saturating_sub(1);
        for (at, mut ask) in gone.into_iter().enumerate() {
            ask.let_go();
            match ask {
                Ask::Permission {
                    mut event,
                    said,
                    tool_name,
                    ..
                } => {
                    let end = match end {
                        End::Denied if at != last && said.is_some() => End::Passed,
                        end => end,
                    };
                    if let Some(now) = at_the_end((&event, &tool_name), said, end) {
                        corrects(&mut event, now, bus);
                    }
                }
                Ask::Questions { items, .. } => {
                    let is_over = matches!(end, End::Passed | End::Denied);
                    for item in items {
                        let is_sent = item.event.settled_by() == Some(Settled::Sent);
                        let is_unproven = is_sent && is_over;
                        let was_elsewhere =
                            item.event.is_shown_elsewhere() || is_unproven || end == End::Denied;
                        if item.event.awaits_user() || is_unproven {
                            let how = was_elsewhere.then_some(Settled::Elsewhere);
                            let now = answered(&item.event, QuestionAnswer::Skipped, how);
                            bus.publish_trace(now);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{SessionId, Stage, TraceKind};

    use super::*;

    fn asked(settled: Option<Settled>, decision: Option<PermissionDecision>) -> TraceEvent {
        let session = SessionId::new();
        let row = TraceEvent::new(session, Stage::Direct, "claude", TraceKind::Permission, "");
        row.with_payload(TracePayload::Permission {
            request_id: "permission-1".to_owned(),
            tool: "Bash".to_owned(),
            detail: "make".to_owned(),
            asked: None,
            decision,
            settled,
        })
    }

    #[test]
    fn nothing_is_called_allowed_that_nobody_saw_run() {
        use PermissionDecision::{AllowOnce, Cancelled, Deny};
        use Settled::{Elsewhere, Here, Sent};
        let (allow, deny) = (Some(AllowOnce), Some(Deny));
        for (row, said, end, now) in [
            ((None, None), None, End::Denied, Some(NOT_THERE)),
            ((None, None), None, End::Passed, Some(NOBODY_KNOWS)),
            ((Some(Elsewhere), None), None, End::Passed, Some(SOMEWHERE)),
            (
                (Some(Elsewhere), Some(Cancelled)),
                None,
                End::Passed,
                Some(NOT_THERE),
            ),
            ((Some(Elsewhere), Some(Cancelled)), None, End::Left, None),
            ((Some(Sent), allow), allow, End::Denied, Some(NOT_THERE)),
            ((Some(Sent), allow), allow, End::Passed, Some(NOT_THERE)),
            ((Some(Sent), allow), allow, End::Left, Some(NOBODY_KNOWS)),
            (
                (Some(Sent), allow),
                allow,
                End::Interrupted,
                Some((AllowOnce, Some(Here))),
            ),
            ((Some(Here), allow), allow, End::Passed, None),
            ((Some(Here), deny), deny, End::Denied, None),
        ] {
            let event = asked(row.0, row.1);
            let told = at_the_end((&event, "Bash"), said, end);
            assert_eq!(told, now, "{row:?} {said:?} {end:?}");
        }
        let sent = asked(Some(Sent), allow);
        let of_a_server = at_the_end((&sent, "mcp__memory__write"), allow, End::Passed);
        assert_eq!(
            of_a_server,
            Some((AllowOnce, Some(Here))),
            "it never says that it ran"
        );
    }
}
