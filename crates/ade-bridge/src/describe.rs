use ade_core::asked::revealed;
use serde_json::Value;

use crate::asked::PLAN_TOOL;
use crate::private::{OUR_TOOLS, kept};

const SUMMARY_LIMIT: usize = 96;
const DETAIL_LIMIT: usize = 400;
const LINE_BREAK: &str = " ↵ ";
pub const PLAN_READY: &str = "Plan ready for review";

pub fn file_name(path: &str) -> &str {
    path.rsplit('/')
        .find(|part| !part.is_empty())
        .unwrap_or(path)
}

pub fn first_line(text: &str, limit: usize) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default();
    shorten(line, limit)
}

pub fn said_line(text: &str, limit: usize) -> String {
    let mut in_code = false;
    let line = text
        .lines()
        .map(|line| {
            let line = line.trim();
            if line.starts_with("```") || line.starts_with("~~~") {
                in_code = !in_code;
                String::new()
            } else if in_code {
                line.to_owned()
            } else {
                plain(line)
            }
        })
        .find(|line| !line.is_empty())
        .unwrap_or_default();
    shorten(&line, limit)
}

fn plain(line: &str) -> String {
    if is_rule(line) {
        return String::new();
    }
    let line = without_heading_marks(line);
    let line = ["- ", "* ", "+ ", "> "]
        .iter()
        .find_map(|mark| line.strip_prefix(mark))
        .unwrap_or(line);
    without_inline_marks(line).trim().to_owned()
}

fn without_inline_marks(line: &str) -> String {
    let mut plain = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(first) = rest.chars().next() {
        if let Some((shown, after)) = code(rest) {
            plain.push_str(shown);
            rest = after;
        } else if let Some((shown, after)) = strong(rest).or_else(|| link(rest)) {
            plain.push_str(&without_inline_marks(shown));
            rest = after;
        } else {
            plain.push(first);
            rest = &rest[first.len_utf8()..];
        }
    }
    plain
}

fn code(text: &str) -> Option<(&str, &str)> {
    let (shown, after) = text.strip_prefix('`')?.split_once('`')?;
    (!shown.is_empty()).then_some((shown, after))
}

fn strong(text: &str) -> Option<(&str, &str)> {
    let (shown, after) = text.strip_prefix("**")?.split_once("**")?;
    (!shown.is_empty() && shown.trim().len() == shown.len()).then_some((shown, after))
}

fn link(text: &str) -> Option<(&str, &str)> {
    let (shown, after) = text.strip_prefix('[')?.split_once("](")?;
    let (address, after) = after.split_once(')')?;
    let is_address = !address.contains(char::is_whitespace)
        && (address.starts_with('#') || address.contains(['/', '.']));
    (!shown.is_empty() && !shown.contains('[') && is_address).then_some((shown, after))
}

fn without_heading_marks(line: &str) -> &str {
    let text = line.trim_start_matches('#');
    if text.len() < line.len() && text.starts_with(' ') {
        text.trim_start()
    } else {
        line
    }
}

fn is_rule(line: &str) -> bool {
    line.len() >= 3
        && line
            .chars()
            .all(|mark| matches!(mark, '-' | '*' | '_' | '='))
}

pub fn shorten(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let kept: String = text.chars().take(limit.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}

fn text<'a>(input: &'a Value, key: &str) -> Option<&'a str> {
    input
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
}

fn path_name(input: &Value) -> Option<&str> {
    ["file_path", "notebook_path", "path"]
        .into_iter()
        .find_map(|key| text(input, key))
        .map(file_name)
}

pub fn is_edit(tool: &str) -> bool {
    matches!(tool, "Edit" | "Write" | "MultiEdit" | "NotebookEdit")
}

pub fn is_subagent(tool: &str) -> bool {
    matches!(tool, "Agent" | "Task")
}

pub fn is_silent(tool: &str) -> bool {
    matches!(
        tool,
        "TodoWrite"
            | "TaskCreate"
            | "TaskUpdate"
            | "TaskList"
            | "TaskGet"
            | "AskUserQuestion"
            | PLAN_TOOL
            | "SubagentHandback"
    ) || drawing(tool).is_some()
}

fn drawing(tool: &str) -> Option<&'static str> {
    match tool.strip_prefix(OUR_TOOLS)? {
        "draw_diagram" => Some("Drawing a diagram"),
        "draw_chart" => Some("Drawing a chart"),
        "draw_picture" => Some("Drawing a picture"),
        _ => None,
    }
}

pub fn tool_label(tool: &str) -> String {
    let tool = revealed(tool);
    let mut parts = tool.split("__");
    match (parts.next(), parts.next(), parts.next()) {
        (Some("mcp"), Some(server), Some(name)) => format!("{server}: {name}"),
        _ => tool.to_string(),
    }
}

pub fn summary(tool: &str, input: &Value) -> String {
    let input = &*kept(tool, input);
    let line = match tool {
        "Read" => path_name(input).map(|name| format!("Read {name}")),
        "Edit" | "MultiEdit" | "NotebookEdit" => {
            path_name(input).map(|name| format!("Edit {name}"))
        }
        "Write" => path_name(input).map(|name| format!("Write {name}")),
        "Glob" => text(input, "pattern").map(|pattern| format!("Find files {pattern}")),
        "Grep" => text(input, "pattern").map(|pattern| format!("Search for {pattern}")),
        "Bash" => text(input, "command").map(|command| first_line(command, SUMMARY_LIMIT)),
        "WebFetch" => text(input, "url").map(|url| format!("Fetch {url}")),
        "WebSearch" => text(input, "query").map(|query| format!("Search the web for {query}")),
        "Skill" => text(input, "skill").map(|skill| format!("Use the {skill} skill")),
        "Agent" | "Task" => text(input, "description").map(str::to_owned),
        PLAN_TOOL => Some(PLAN_READY.to_owned()),
        _ => [
            "description",
            "query",
            "pattern",
            "command",
            "url",
            "prompt",
        ]
        .into_iter()
        .find_map(|key| text(input, key))
        .map(|value| format!("{} {}", tool_label(tool), first_line(value, SUMMARY_LIMIT))),
    };
    shorten(
        &revealed(&line.unwrap_or_else(|| tool_label(tool))),
        SUMMARY_LIMIT,
    )
}

pub fn activity(tool: &str, input: &Value) -> String {
    let line = match tool {
        "Read" => path_name(input).map(|name| format!("Reading {name}")),
        "Edit" | "MultiEdit" | "NotebookEdit" => {
            path_name(input).map(|name| format!("Editing {name}"))
        }
        "Write" => path_name(input).map(|name| format!("Writing {name}")),
        "Glob" | "Grep" => Some("Searching the project".to_owned()),
        "Bash" => text(input, "description")
            .or_else(|| text(input, "command"))
            .map(|command| format!("Running {}", first_line(command, 72))),
        "WebFetch" | "WebSearch" => Some("Searching the web".to_owned()),
        "Agent" | "Task" => text(input, "description").map(|what| format!("Subagent: {what}")),
        "AskUserQuestion" => Some("Asking you a question".to_owned()),
        PLAN_TOOL => Some(PLAN_READY.to_owned()),
        "TodoWrite" | "TaskCreate" | "TaskUpdate" => Some("Updating tasks".to_owned()),
        _ => drawing(tool).map(str::to_owned),
    };
    shorten(
        &revealed(&line.unwrap_or_else(|| format!("Using {}", tool_label(tool)))),
        SUMMARY_LIMIT,
    )
}

pub fn detail(tool: &str, input: &Value) -> String {
    let input = &*kept(tool, input);
    if tool == PLAN_TOOL {
        let title = said_line(text(input, "plan").unwrap_or_default(), SUMMARY_LIMIT);
        return revealed(&title).into_owned();
    }
    let found = match tool {
        "Bash" => text(input, "command"),
        "WebFetch" => text(input, "url"),
        "WebSearch" => text(input, "query"),
        _ => [
            "file_path",
            "notebook_path",
            "path",
            "command",
            "url",
            "pattern",
        ]
        .into_iter()
        .find_map(|key| text(input, key)),
    };
    match found {
        Some(found) => one_line(found),
        None if input.is_null() => String::new(),
        None => one_line(&input.to_string()),
    }
}

fn one_line(whole: &str) -> String {
    let shown = revealed(whole);
    let lines: Vec<&str> = shown
        .split('\n')
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    shorten(&lines.join(LINE_BREAK), DETAIL_LIMIT)
}

pub fn output(response: &Value, limit: usize) -> String {
    let text = match response {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        Value::Object(fields) if fields.get("content").is_some_and(Value::is_array) => {
            written(&fields["content"]).unwrap_or_else(|| response.to_string())
        }
        Value::Object(fields) => {
            let streams: Vec<&str> = ["stdout", "stderr", "content", "result", "text"]
                .into_iter()
                .filter_map(|key| fields.get(key).and_then(Value::as_str))
                .filter(|text| !text.is_empty())
                .collect();
            if streams.is_empty() {
                response.to_string()
            } else {
                streams.join("\n")
            }
        }
        blocks => written(blocks).unwrap_or_else(|| blocks.to_string()),
    };
    clip(&text, limit)
}

fn written(blocks: &Value) -> Option<String> {
    let texts: Vec<&str> = blocks
        .as_array()?
        .iter()
        .filter_map(|block| text(block, "text"))
        .collect();
    (!texts.is_empty()).then(|| texts.join("\n\n"))
}

pub fn clip(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_owned();
    }
    let mut end = limit;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\n… {} more bytes", &text[..end], text.len() - end)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{first_line, output, said_line};

    #[test]
    fn what_a_tool_wrote_in_blocks_is_read_as_text() {
        let blocks = json!([{ "type": "text", "text": "## Done" }, { "type": "text", "text": "Two files." }]);
        let report = json!({ "status": "completed", "agentId": "a1", "content": blocks });
        assert_eq!(output(&report, 80), "## Done\n\nTwo files.");
        assert_eq!(output(&blocks, 80), "## Done\n\nTwo files.");
        let picture = json!([{ "type": "image" }]);
        assert_eq!(output(&picture, 80), picture.to_string());
    }

    #[test]
    fn what_the_agent_said_is_summed_up_without_markdown_marks() {
        assert_eq!(said_line("## Summary\n\nDone.", 80), "Summary");
        assert_eq!(
            said_line("- renamed `Money` to **Amount**", 80),
            "renamed Money to Amount"
        );
        assert_eq!(said_line("```rust\nfn main() {}\n```", 80), "fn main() {}");
        assert_eq!(said_line("---\n> quoted words", 80), "quoted words");
    }

    #[test]
    fn marks_that_are_not_markdown_stay_in_the_summary() {
        assert_eq!(said_line("#include is missing", 80), "#include is missing");
        assert_eq!(said_line("2 * 3 - 1 is 5", 80), "2 * 3 - 1 is 5");
        assert_eq!(
            said_line("-v prints the version", 80),
            "-v prints the version"
        );
    }

    #[test]
    fn code_and_arithmetic_are_summed_up_as_they_were_written() {
        assert_eq!(
            said_line("```python\nprint(f\"**{name}**\")\n```", 80),
            "print(f\"**{name}**\")"
        );
        assert_eq!(said_line("```sh\n# install it\n```", 80), "# install it");
        assert_eq!(
            said_line("~~~\n# kept as it is\n~~~", 80),
            "# kept as it is"
        );
        assert_eq!(
            said_line("call f(**kwargs) with 2 ** 10", 80),
            "call f(**kwargs) with 2 ** 10"
        );
        assert_eq!(
            said_line("use `f(**kwargs)` here", 80),
            "use f(**kwargs) here"
        );
        assert_eq!(
            said_line("handlers[0](event) runs", 80),
            "handlers[0](event) runs"
        );
    }

    #[test]
    fn a_link_is_summed_up_by_its_words() {
        assert_eq!(
            said_line(
                "See [the **payment** flow](https://example.com/pay) first.",
                80
            ),
            "See the payment flow first."
        );
        assert_eq!(
            said_line("Read [the notes](docs/notes.md).", 80),
            "Read the notes."
        );
    }

    #[test]
    fn a_command_keeps_its_backticks_in_its_summary() {
        assert_eq!(first_line("echo `date`\nexit", 80), "echo `date`");
    }
}
