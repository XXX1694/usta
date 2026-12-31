use std::time::Duration;

use ade_core::{Asked, AskedKind};
use serde_json::Value;
use similar::{ChangeTag, TextDiff};

use crate::private::{as_a_password, is_private, kept};

const DIFF_PATIENCE: Duration = Duration::from_millis(200);

pub const PLAN_TOOL: &str = "ExitPlanMode";
pub const QUESTION_TOOL: &str = "AskUserQuestion";
pub const COMMAND_IS_NOT_NAMED: &str = "command_is_not_named";
const NOT_NAMED: &str = "The agent did not name the command. Usta cannot check it.";

pub fn asked(tool: &str, input: &Value, is_password: bool, steps: Option<&str>) -> Asked {
    if is_private(tool) {
        let shown = if is_password {
            whole(&as_a_password(tool, input))
        } else {
            whole(input)
        };
        let led = steps.map(|steps| format!("{steps}\n\n{shown}"));
        return whole_input(&kept(tool, input)).never_saving(&led.unwrap_or(shown));
    }
    if let Some(steps) = steps {
        return Asked::new(AskedKind::Input, steps);
    }
    let shaped = match tool {
        "Bash" => command(input),
        "Edit" => edit(input),
        "MultiEdit" => multi_edit(input),
        "Write" => write(input),
        "NotebookEdit" => notebook(input),
        PLAN_TOOL => plan(input),
        _ => None,
    };
    shaped.unwrap_or_else(|| whole_input(input))
}

fn field<'a>(input: &'a Value, key: &str) -> Option<&'a str> {
    input.get(key).and_then(Value::as_str)
}

fn flag(input: &Value, key: &str) -> bool {
    input.get(key).and_then(Value::as_bool) == Some(true)
}

fn command(input: &Value) -> Option<Asked> {
    let mut asked = Asked::new(AskedKind::Command, field(input, "command")?);
    if flag(input, "dangerouslyDisableSandbox") {
        asked = asked.noting("Runs outside the sandbox");
    }
    if flag(input, "run_in_background") {
        asked = asked.noting("Runs in the background");
    }
    if flag(input, COMMAND_IS_NOT_NAMED) {
        asked = asked.noting(NOT_NAMED);
    }
    Some(asked)
}

fn signed(sign: char, text: &str) -> impl Iterator<Item = String> + '_ {
    text.split_inclusive('\n')
        .map(move |line| format!("{sign}{}", line.strip_suffix('\n').unwrap_or(line)))
}

fn replacement(old: &str, new: &str) -> Vec<String> {
    TextDiff::configure()
        .timeout(DIFF_PATIENCE)
        .diff_lines(old, new)
        .iter_all_changes()
        .map(|change| {
            let sign = match change.tag() {
                ChangeTag::Delete => '-',
                ChangeTag::Insert => '+',
                ChangeTag::Equal => ' ',
            };
            let line = change.value();
            format!("{sign}{}", line.strip_suffix('\n').unwrap_or(line))
        })
        .collect()
}

fn ending_in_newline(text: &str) -> String {
    if text.is_empty() || text.ends_with('\n') {
        text.to_owned()
    } else {
        format!("{text}\n")
    }
}

fn changed(input: &Value) -> Option<Vec<String>> {
    let old = ending_in_newline(field(input, "old_string")?);
    let new = ending_in_newline(field(input, "new_string")?);
    Some(replacement(&old, &new))
}

fn change(input: &Value, lines: &[String]) -> Option<Asked> {
    let path = field(input, "file_path").or_else(|| field(input, "notebook_path"))?;
    Some(Asked::new(AskedKind::Change, &lines.join("\n")).at(path))
}

fn edit(input: &Value) -> Option<Asked> {
    let asked = change(input, &changed(input)?)?;
    Some(if flag(input, "replace_all") {
        asked.noting("Replaces every occurrence")
    } else {
        asked
    })
}

fn multi_edit(input: &Value) -> Option<Asked> {
    let edits = input.get("edits")?.as_array()?;
    let mut lines = Vec::new();
    for (index, edit) in edits.iter().enumerate() {
        let every = if flag(edit, "replace_all") {
            ", every occurrence"
        } else {
            ""
        };
        lines.push(format!("@@ edit {} of {}{every}", index + 1, edits.len()));
        lines.extend(changed(edit)?);
    }
    change(input, &lines)
}

fn write(input: &Value) -> Option<Asked> {
    let content = field(input, "content")?;
    let lines: Vec<String> = signed('+', content).collect();
    let asked = change(input, &lines)?;
    Some(if content.is_empty() {
        asked.noting("The file would be empty")
    } else {
        asked
    })
}

fn notebook(input: &Value) -> Option<Asked> {
    let cell = field(input, "cell_id");
    let mode = field(input, "edit_mode").unwrap_or("replace");
    let source = field(input, "new_source").unwrap_or_default();
    let note = match (mode, cell) {
        ("delete", Some(cell)) => format!("Deletes cell {cell}"),
        ("delete", None) => "Deletes a cell".to_owned(),
        ("insert", Some(cell)) => format!("Inserts a cell after {cell}"),
        ("insert", None) => "Inserts a cell at the top".to_owned(),
        (_, Some(cell)) => format!("Replaces cell {cell}"),
        (_, None) => "Replaces a cell".to_owned(),
    };
    let lines: Vec<String> = if mode == "delete" {
        Vec::new()
    } else {
        signed('+', source).collect()
    };
    Some(change(input, &lines)?.noting(note))
}

fn plan(input: &Value) -> Option<Asked> {
    let path = field(input, "planFilePath").filter(|path| !path.is_empty());
    let asked = match field(input, "plan").filter(|plan| !plan.trim().is_empty()) {
        Some(plan) => Asked::new(AskedKind::Plan, plan),
        None => {
            path?;
            Asked::new(AskedKind::Plan, "")
                .noting("The request did not include the text of the plan")
        }
    };
    Some(match path {
        Some(path) => asked.at(path),
        None => asked,
    })
}

fn whole_input(input: &Value) -> Asked {
    Asked::new(AskedKind::Input, &whole(input))
}

fn whole(input: &Value) -> String {
    let only = input
        .as_object()
        .filter(|fields| fields.len() == 1)
        .and_then(|fields| fields.values().next())
        .and_then(Value::as_str);
    match only {
        Some(only) => only.to_owned(),
        None if input.is_null() => String::new(),
        None => format!("{input:#}"),
    }
}
