use ade_words::Told;
const OPENING: &str = "<task-notification>";
const CLOSING: &str = "</task-notification>";
const RUNNING: &str = "running";
const COMPLETED: &str = "completed";
const MESSAGE: &str = "<agent-message from=\"";
const MESSAGE_END: &str = "\n</agent-message>";
const HAND_BACK: &str = "[Subagent hand-back]";
const PREAMBLE_END: &str = "The report follows:\n";
const MARGIN: &str = "  ";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Report {
    pub(crate) task: String,
    pub(crate) status: Option<String>,
    pub(crate) summary: String,
    pub(crate) result: Option<String>,
    pub(crate) used: Option<Used>,
    pub(crate) call: Option<String>,
    pub(crate) handed_back: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Used {
    pub(crate) tokens: u64,
    pub(crate) tools: u32,
    pub(crate) milliseconds: u64,
}

impl Report {
    pub(crate) fn is_final(&self) -> bool {
        self.status.as_deref().is_some_and(|said| said != RUNNING)
    }

    fn read(block: &str) -> Option<Self> {
        let field = |name: &str| {
            let (_, rest) = block.split_once(&format!("<{name}>"))?;
            let (value, _) = rest.split_once(&format!("</{name}>"))?;
            Some(unescaped(value.trim())).filter(|value| !value.is_empty())
        };
        Some(Self {
            task: field("task-id")?,
            status: field("status"),
            summary: field("summary")?,
            result: field("result"),
            used: field("subagent_tokens").and_then(|tokens| {
                Some(Used {
                    tokens: tokens.parse().ok()?,
                    tools: field("tool_uses")
                        .and_then(|it| it.parse().ok())
                        .unwrap_or(0),
                    milliseconds: field("duration_ms")
                        .and_then(|it| it.parse().ok())
                        .unwrap_or(0),
                })
            }),
            call: field("tool-use-id"),
            handed_back: false,
        })
    }
}

pub(crate) fn is_a_note(text: &str) -> bool {
    text.trim_start().starts_with(OPENING)
}

pub(crate) fn reports_in(prompt: &str) -> Option<Vec<Report>> {
    let mut rest = prompt.trim();
    let mut found = Vec::new();
    while !rest.is_empty() {
        let (report, after) = notification(rest).or_else(|| message(rest))?;
        found.push(report);
        rest = after.trim_start();
    }
    (!found.is_empty()).then_some(found)
}

fn notification(text: &str) -> Option<(Report, &str)> {
    let (block, after) = text.strip_prefix(OPENING)?.split_once(CLOSING)?;
    Some((Report::read(block)?, after))
}

fn message(text: &str) -> Option<(Report, &str)> {
    let (sender, rest) = text.strip_prefix(MESSAGE)?.split_once("\">\n")?;
    let (body, after) = rest.split_once(MESSAGE_END)?;
    let handed_back = body.starts_with(HAND_BACK);
    let said = match body.split_once(PREAMBLE_END) {
        Some((_, report)) if handed_back => without_margin(report),
        _ => body.to_owned(),
    };
    let report = Report {
        task: sender.to_owned(),
        status: handed_back.then(|| COMPLETED.to_owned()),
        summary: match handed_back {
            true => Told::SubagentReported.in_english(),
            false => Told::MessageFromASubagent.in_english(),
        },
        result: Some(said.trim().to_owned()),
        used: None,
        call: None,
        handed_back,
    };
    Some((report, after))
}

fn without_margin(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(|line| line.strip_prefix(MARGIN).unwrap_or(line))
        .collect();
    lines.join("\n")
}

fn unescaped(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(task: &str, summary: &str) -> String {
        format!(
            "<task-notification>\n<task-id>{task}</task-id>\n<status>completed</status>\n\
             <summary>{summary}</summary>\n</task-notification>"
        )
    }

    #[test]
    fn several_reports_can_come_in_one_prompt() {
        let prompt = format!("{}\n{}\n", block("a1", "One"), block("b2", "a &lt;b&gt;"));
        let found = reports_in(&prompt).unwrap();
        let read: Vec<(&str, &str)> = found
            .iter()
            .map(|report| (report.task.as_str(), report.summary.as_str()))
            .collect();
        assert_eq!(read, [("a1", "One"), ("b2", "a <b>")]);
        assert!(found.iter().all(Report::is_final));
    }

    #[test]
    fn words_beside_a_report_make_it_a_message_of_a_person() {
        assert_eq!(reports_in(&format!("Look: {}", block("a1", "One"))), None);
        assert_eq!(reports_in(&format!("{} why?", block("a1", "One"))), None);
        assert_eq!(reports_in("<task-notification>"), None);
        assert_eq!(reports_in(&block("", "One")), None);
        assert_eq!(reports_in(""), None);
        let written = "<agent-message from=\"a1\">\nHello\n</agent-message>";
        assert_eq!(reports_in(&format!("Why do I see {written}")), None);
        assert_eq!(reports_in(&format!("{written}\nwhat is this?")), None);
        assert_eq!(reports_in("<agent-message from=\"a1\"> is odd"), None);
    }

    #[test]
    fn a_message_of_an_agent_is_read_as_it_was_written() {
        let prompt = "<agent-message from=\"a1\">\nHalf way there.\n</agent-message>";
        let found = reports_in(prompt).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].task, "a1");
        assert!(!found[0].is_final());
        assert_eq!(found[0].summary, "Message from a subagent");
        assert_eq!(found[0].result.as_deref(), Some("Half way there."));
    }
}
