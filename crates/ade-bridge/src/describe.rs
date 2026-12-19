use serde_json::Value;

const SUMMARY_LIMIT: usize = 96;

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
        "TodoWrite" | "TaskCreate" | "TaskUpdate" | "TaskList" | "TaskGet" | "AskUserQuestion"
    )
}

pub fn tool_label(tool: &str) -> String {
    let mut parts = tool.split("__");
    match (parts.next(), parts.next(), parts.next()) {
        (Some("mcp"), Some(server), Some(name)) => format!("{server}: {name}"),
        _ => tool.to_owned(),
    }
}

pub fn summary(tool: &str, input: &Value) -> String {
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
    shorten(&line.unwrap_or_else(|| tool_label(tool)), SUMMARY_LIMIT)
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
        "WebFetch" | "WebSearch" => Some("Looking something up on the web".to_owned()),
        "Agent" | "Task" => text(input, "description").map(|what| format!("Subagent: {what}")),
        "AskUserQuestion" => Some("Asking you a question".to_owned()),
        "TodoWrite" | "TaskCreate" | "TaskUpdate" => Some("Updating the task list".to_owned()),
        _ => None,
    };
    shorten(
        &line.unwrap_or_else(|| format!("Using {}", tool_label(tool))),
        SUMMARY_LIMIT,
    )
}

pub fn detail(tool: &str, input: &Value) -> String {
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
        Some(found) => shorten(found, 400),
        None if input.is_null() => String::new(),
        None => shorten(&input.to_string(), 400),
    }
}

pub fn output(response: &Value, limit: usize) -> String {
    let text = match response {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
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
        other => other.to_string(),
    };
    clip(&text, limit)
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
