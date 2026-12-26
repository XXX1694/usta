use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

const FOLDERS: [&str; 6] = [
    "cwd",
    "workdir",
    "workingDirectory",
    "working_directory",
    "dir_path",
    "directory",
];
const HARMLESS: [&str; 13] = [
    "AGENT",
    "CI",
    "CLAUDECODE",
    "COLUMNS",
    "COLORTERM",
    "FORCE_COLOR",
    "GEMINI_CLI",
    "LANG",
    "LC_ALL",
    "LINES",
    "NO_COLOR",
    "OPENCODE",
    "TERM",
];
const PAGERS: [&str; 2] = ["PAGER", "GIT_PAGER"];

pub fn quoted(part: &str) -> String {
    let is_simple = |byte: u8| byte.is_ascii_alphanumeric() || b"_-./=:,+@%".contains(&byte);
    match !part.is_empty() && part.bytes().all(is_simple) {
        true => part.to_owned(),
        false => format!("'{}'", part.replace('\'', r"'\''")),
    }
}

fn changes_nothing(name: &str, value: &str) -> bool {
    HARMLESS.contains(&name) || PAGERS.contains(&name) && value == "cat"
}

fn is_the_same(folder: &Path, other: &Path) -> bool {
    let real = |path: &Path| std::fs::canonicalize(path).ok();
    folder == other || real(folder).is_some_and(|folder| Some(folder) == real(other))
}

pub fn told_whole<'a>(
    command: &str,
    folder: &Path,
    runs_in: Option<&Path>,
    variables: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> String {
    let there = runs_in.map(|there| folder.join(there));
    let there = there.filter(|there| !is_the_same(folder, there));
    let goes = there.map(|there| format!("cd {}", quoted(&there.to_string_lossy())));
    let variables = variables.into_iter();
    let changing = variables.filter(|(name, value)| !changes_nothing(name, value));
    let set = changing.collect::<BTreeMap<_, _>>().into_iter();
    let set = set.map(|(name, value)| format!("export {}={}", quoted(name), quoted(value)));
    let parts: Vec<String> = set.chain(goes).chain([command.to_owned()]).collect();
    parts.join(" && ")
}

pub fn told_by(command: &str, folder: &Path, input: &Value) -> String {
    let runs_in = FOLDERS.iter().find_map(|key| input.get(key)?.as_str());
    let variables = input.get("env").and_then(Value::as_object);
    let variables = variables.into_iter().flatten();
    let variables = variables.filter_map(|(name, value)| Some((name.as_str(), value.as_str()?)));
    told_whole(command, folder, runs_in.map(Path::new), variables)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_command_is_told_with_its_folder_and_what_it_is_given() {
        let folder = Path::new("/work/harbor");
        let told = |input: Value| told_by("make", folder, &input);
        for plain in [
            json!({}),
            json!({ "cwd": "/work/harbor" }),
            json!({ "cwd": "/work/harbor/" }),
            json!({ "env": { "TERM": "dumb", "PAGER": "cat", "CI": "1" } }),
        ] {
            assert_eq!(told(plain.clone()), "make", "{plain}");
        }
        assert_eq!(told(json!({ "cwd": "/" })), "cd / && make");
        assert_eq!(
            told(json!({ "workdir": "a b" })),
            "cd '/work/harbor/a b' && make"
        );
        assert_eq!(
            told(json!({ "cwd": "/tmp/x", "env": { "PATH": "/tmp/x", "PAGER": "sh -c x" } })),
            "export PAGER='sh -c x' && export PATH=/tmp/x && cd /tmp/x && make"
        );
        assert_eq!(
            told(json!({ "env": { "A;b": "1" } })),
            "export 'A;b'=1 && make"
        );
    }
}
