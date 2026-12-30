use ade_core::asked::revealed;
use ade_core::deeds::{self, Tense};
use ade_core::guard::{self, Guard};
use ade_core::wish::{Place, Request, Wish};
use ade_core::{Fact, Line};
use ade_words::{Told, Tongue, said_in};
use serde_json::Value;

use crate::asked::PLAN_TOOL;
use crate::private::kept;

const SUMMARY_LIMIT: usize = 96;
const DETAIL_LIMIT: usize = 400;
const PICTURE: &str = "[image]";
const LINE_BREAK: &str = " ↵ ";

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
    ) || deeds::is_silent(tool)
}

pub fn deed(tool: &str, tense: Tense, input: &Value, named: Option<&str>) -> Option<String> {
    let deed = deeds::of(tool)?;
    let own = named.is_none().then(|| deeds::named(tool, input)).flatten();
    let named = named.or(own.as_deref());
    Some(said_in(Tongue::English, || deed.say(tense, named)))
}

pub fn uncapitalized(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(letters).collect()
    })
}

pub fn tool_label(tool: &str) -> String {
    let tool = revealed(tool);
    let mut parts = tool.split("__");
    match (parts.next(), parts.next(), parts.next()) {
        (Some("mcp"), Some(server), Some(name)) => format!("{server}: {name}"),
        _ => tool.to_string(),
    }
}

fn doing(tool: &str, input: &Value, named: Option<&str>) -> Option<Line> {
    deeds::of(tool)?;
    let own = named.is_none().then(|| deeds::named(tool, input)).flatten();
    let named = named.map(str::to_owned).or(own).map(|named| shown(&named));
    let tool = tool.to_owned();
    Some(Fact::Deed { tool, named }.into())
}

fn cut(line: Line) -> Line {
    line.map(|text| shorten(&revealed(text), SUMMARY_LIMIT))
}

pub fn summary(tool: &str, input: &Value, named: Option<&str>) -> Line {
    let input = &*kept(tool, input);
    if let Some(line) = doing(tool, input, named) {
        return cut(line);
    }
    let words = deeds::label(tool);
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
        PLAN_TOOL => Some(Told::PlanReady.in_english()),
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
        .map(|value| format!("{words} {}", first_line(value, SUMMARY_LIMIT))),
    };
    cut(line.unwrap_or(words).into())
}

fn shown(text: &str) -> String {
    revealed(text).into_owned()
}

pub fn note(tool: &str, input: &Value) -> Option<String> {
    let said = text(input, "description").filter(|_| tool == "Bash")?;
    Some(shown(&first_line(said, SUMMARY_LIMIT)))
}

pub fn wants(tool: &str, input: &Value, replaces: bool, place: Place<'_>) -> Wish {
    let what = match tool {
        deeds::SHELL_TOOL => text(input, "command"),
        "WebFetch" => text(input, "url"),
        _ => ["file_path", "notebook_path", "path"]
            .into_iter()
            .find_map(|key| text(input, key)),
    };
    let request = Request {
        tool,
        what: what.unwrap_or_default(),
        replaces,
        place,
    };
    let wish = request.wish();
    match guard_of(tool, input, place) {
        Some(guard) => wish.guarded(guard),
        None => wish,
    }
}

pub fn guard_of(tool: &str, input: &Value, place: Place<'_>) -> Option<Guard> {
    if let Some(guard) = guard::on_a_phone(tool, input) {
        return Some(guard);
    }
    if !guard::is_on() {
        return None;
    }
    let by_command = shell_line(input).and_then(|command| guard::asks(command, place));
    by_command.or_else(|| guard::by_name(tool))
}

pub fn shell_line(input: &Value) -> Option<&str> {
    text(input, "command")
}

pub fn activity(tool: &str, input: &Value, named: Option<&str>, place: Place<'_>) -> Line {
    let file = || path_name(input).map(shown);
    let told = |told: Told| Some(Line::from(told));
    let line = match tool {
        "Read" => file().and_then(|file| told(Told::Reading { file })),
        "Edit" | "MultiEdit" | "NotebookEdit" => {
            file().and_then(|file| told(Told::Editing { file }))
        }
        "Write" => file().and_then(|file| told(Told::Writing { file })),
        "Glob" | "Grep" => told(Told::SearchingTheProject),
        "Bash" => Some(Fact::Runs(wants(tool, input, false, place)).into()),
        "WebFetch" | "WebSearch" => told(Told::SearchingTheWeb),
        "Agent" | "Task" => text(input, "description")
            .map(shown)
            .and_then(|task| told(Told::SentASubagent { task })),
        "AskUserQuestion" => told(Told::AskingYou),
        PLAN_TOOL => told(Told::PlanReady),
        "TodoWrite" | "TaskCreate" | "TaskUpdate" => told(Told::UpdatingTasks),
        "ToolSearch" => told(Told::GettingTools),
        _ => doing(tool, &kept(tool, input), named),
    };
    let unknown = || Fact::Deed {
        tool: tool.to_owned(),
        named: None,
    };
    cut(line.unwrap_or_else(|| unknown().into()))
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
    let is_a_picture = |block: &Value| text(block, "type") == Some("image");
    match texts.is_empty() {
        false => Some(texts.join("\n\n")),
        true => blocks
            .as_array()?
            .iter()
            .any(is_a_picture)
            .then(|| PICTURE.to_owned()),
    }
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
mod tests;
