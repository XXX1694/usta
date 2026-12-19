use serde_json::Value;

use crate::describe::clip;

const DIFF_LIMIT: usize = 96 * 1024;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileChange {
    pub path: String,
    pub added: u32,
    pub removed: u32,
    pub diff: String,
    pub created: bool,
}

pub fn file_change(input: &Value, response: &Value) -> FileChange {
    let path = ["filePath", "file_path", "notebook_path"]
        .into_iter()
        .find_map(|key| response.get(key).or_else(|| input.get(key)))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let hunks = response
        .get("structuredPatch")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let created = response.get("type").and_then(Value::as_str) == Some("create")
        || (hunks.is_empty() && response.get("originalFile").is_some_and(Value::is_null));
    let lines = if hunks.is_empty() {
        whole_file(input, response, created)
    } else {
        hunks.iter().flat_map(hunk).collect()
    };
    let count = |sign: char| {
        let found = lines
            .iter()
            .filter(|line| {
                line.starts_with(sign) && !line.starts_with("+++") && !line.starts_with("---")
            })
            .count();
        u32::try_from(found).unwrap_or(u32::MAX)
    };
    FileChange {
        path,
        added: count('+'),
        removed: count('-'),
        diff: clip(&lines.join("\n"), DIFF_LIMIT),
        created,
    }
}

fn hunk(hunk: &Value) -> Vec<String> {
    let number = |key: &str| hunk.get(key).and_then(Value::as_u64).unwrap_or(0);
    let mut lines = vec![format!(
        "@@ -{},{} +{},{} @@",
        number("oldStart"),
        number("oldLines"),
        number("newStart"),
        number("newLines")
    )];
    lines.extend(
        hunk.get("lines")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned),
    );
    lines
}

fn whole_file(input: &Value, response: &Value, created: bool) -> Vec<String> {
    let content = ["content", "new_string"]
        .into_iter()
        .find_map(|key| response.get(key).or_else(|| input.get(key)))
        .and_then(Value::as_str);
    let Some(content) = content.filter(|_| created) else {
        return Vec::new();
    };
    let body: Vec<String> = content.lines().map(|line| format!("+{line}")).collect();
    let mut lines = vec![format!("@@ -0,0 +1,{} @@", body.len())];
    lines.extend(body);
    lines
}
