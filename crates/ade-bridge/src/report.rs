const OPENING: &str = "<task-notification>";
const CLOSING: &str = "</task-notification>";
const RUNNING: &str = "running";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Report {
    pub(crate) task: String,
    pub(crate) status: Option<String>,
    pub(crate) summary: String,
    pub(crate) result: Option<String>,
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
        })
    }
}

pub(crate) fn reports_in(prompt: &str) -> Option<Vec<Report>> {
    let mut rest = prompt.trim();
    let mut found = Vec::new();
    while !rest.is_empty() {
        let (block, after) = rest.strip_prefix(OPENING)?.split_once(CLOSING)?;
        found.push(Report::read(block)?);
        rest = after.trim_start();
    }
    (!found.is_empty()).then_some(found)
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
    }
}
