use ade_core::asked::revealed;
use serde_json::Value;

use ade_core::deeds;

use crate::describe::shorten;

const CONTENT: usize = 160;
const BRIEF: usize = 16;
const ONCE: &str = "allows this once, Claude Code offers nothing to remember here";

const UNKNOWN: &str = "changes a permission setting Usta does not know";

pub fn meaning(suggestions: &[Value]) -> Vec<String> {
    if suggestions.is_empty() {
        return vec![ONCE.to_owned()];
    }
    suggestions.iter().map(one).collect()
}

pub fn brief(suggestions: &[Value]) -> Option<String> {
    let [only] = suggestions else {
        return None;
    };
    let reach = match field(only, "destination") {
        "session" | "cliArg" => "for this session",
        "localSettings" => "in this project",
        _ => return None,
    };
    let is_allowed = matches!(field(only, "behavior"), "allow" | "");
    if !is_allowed || field(only, "type") != "addRules" {
        return None;
    }
    let [rule] = only.get("rules")?.as_array()?.as_slice() else {
        return None;
    };
    let content = field(rule, "ruleContent");
    let prefix = content.strip_suffix(":*").or(content.strip_suffix(" *"))?;
    let is_a_command = field(rule, "toolName") == "Bash" && !prefix.trim().is_empty();
    let is_plain = |letter: char| letter != '*' && !letter.is_control();
    let is_plain = prefix.chars().all(is_plain) && revealed(prefix) == prefix;
    (is_a_command && is_plain && prefix.chars().count() <= BRIEF)
        .then(|| format!("\"{prefix} …\" {reach}"))
}

fn one(suggestion: &Value) -> String {
    let kind = field(suggestion, "type");
    let said = match kind {
        "setMode" => mode(field(suggestion, "mode")),
        "addDirectories" => folders(suggestion).map(|it| format!("lets the agent work in {it}")),
        "removeDirectories" => {
            folders(suggestion).map(|it| format!("no longer lets the agent work in {it}"))
        }
        "addRules" => rules(suggestion),
        "replaceRules" => rules(suggestion).map(|it| format!("replaces the earlier rules: {it}")),
        "removeRules" => uses(suggestion).map(|it| format!("takes back the rule for {it}")),
        _ => None,
    };
    match said {
        Some(said) => format!("{said}{}", reach(field(suggestion, "destination"))),
        None if kind.is_empty() => UNKNOWN.to_owned(),
        None => format!("{UNKNOWN}, {}", shown(kind)),
    }
}

fn field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn shown(text: &str) -> String {
    shorten(&revealed(text), CONTENT)
}

fn mode(mode: &str) -> Option<String> {
    Some(match mode {
        "acceptEdits" => "accepts every edit without asking".to_owned(),
        "bypassPermissions" => "allows everything without asking".to_owned(),
        "dontAsk" => "refuses whatever is not allowed yet, without asking".to_owned(),
        "" => return None,
        other => format!("switches to the {} mode", shown(other)),
    })
}

fn folders(suggestion: &Value) -> Option<String> {
    let folders = suggestion.get("directories")?.as_array()?;
    listed(folders.iter().filter_map(Value::as_str).map(shown))
}

fn rules(suggestion: &Value) -> Option<String> {
    let uses = uses(suggestion)?;
    Some(match field(suggestion, "behavior") {
        "deny" => format!("refuses {uses}"),
        "ask" => format!("asks each time about {uses}"),
        _ => format!("allows {uses} without asking"),
    })
}

fn uses(suggestion: &Value) -> Option<String> {
    listed(suggestion.get("rules")?.as_array()?.iter().map(rule))
}

fn rule(rule: &Value) -> String {
    let (tool, content) = (field(rule, "toolName"), field(rule, "ruleContent"));
    let prefix = content.strip_suffix(":*").or(content.strip_suffix(" *"));
    match (tool, content, prefix) {
        (tool, "" | "*", _) => format!("every use of {}", deeds::label(tool)),
        ("Bash", _, Some(prefix)) => {
            format!("commands that start with \"{}\"", shown(prefix))
        }
        ("Bash", command, None) => format!("the command \"{}\"", shown(command)),
        (tool, content, _) => format!("{} for \"{}\"", deeds::label(tool), shown(content)),
    }
}

fn listed(parts: impl Iterator<Item = String>) -> Option<String> {
    let parts: Vec<String> = parts.collect();
    match parts.as_slice() {
        [] => None,
        [only] => Some(only.clone()),
        [rest @ .., last] => Some(format!("{} and {last}", rest.join(", "))),
    }
}

fn reach(destination: &str) -> &'static str {
    match destination {
        "session" | "cliArg" => " for the rest of the session",
        "localSettings" => " in this project",
        "projectSettings" => " in this project for everyone who works on it",
        "userSettings" => " in every project",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn says(suggestion: Value) -> String {
        meaning(&[suggestion]).join("; ")
    }

    #[test]
    fn a_mode_is_named_by_what_it_lets_the_agent_do() {
        let mode =
            |mode: &str| says(json!({ "type": "setMode", "mode": mode, "destination": "session" }));
        assert_eq!(
            mode("acceptEdits"),
            "accepts every edit without asking for the rest of the session"
        );
        assert_eq!(
            mode("bypassPermissions"),
            "allows everything without asking for the rest of the session"
        );
        assert_eq!(
            mode("plan"),
            "switches to the plan mode for the rest of the session"
        );
    }

    #[test]
    fn only_a_short_rule_that_stays_near_fits_on_its_button() {
        let rule = |tool: &str, content: &str, destination: &str| {
            brief(&[json!({
                "type": "addRules",
                "rules": [{ "toolName": tool, "ruleContent": content }],
                "behavior": "allow",
                "destination": destination,
            })])
        };
        let short = |reach: &str| Some(format!("\"npm test …\" {reach}"));
        let here = short("in this project");
        assert_eq!(rule("Bash", "npm test:*", "localSettings"), here);
        let now = short("for this session");
        assert_eq!(rule("Bash", "npm test *", "session"), now);
        assert_eq!(rule("Bash", "npm test:*", "userSettings"), None);
        assert_eq!(rule("Bash", "npm test:*", "projectSettings"), None);
        assert_eq!(rule("Bash", ":*", "session"), None, "everything");
        assert_eq!(rule("Bash", "ls -la", "session"), None);
        assert_eq!(rule("Read", "//etc/**", "session"), None);
        assert_eq!(rule("Bash", "a\u{202E}b:*", "session"), None);
        assert_eq!(rule("Bash", "git * push:*", "session"), None);
        assert_eq!(rule("Bash", "npm test\nrm:*", "session"), None);
        let long = format!("{}:*", "word ".repeat(12));
        assert_eq!(rule("Bash", &long, "session"), None);
        let two = json!({ "type": "addRules", "rules": [
            { "toolName": "Bash", "ruleContent": "ls:*" },
            { "toolName": "Bash", "ruleContent": "rm:*" },
        ], "behavior": "allow", "destination": "session" });
        assert_eq!(brief(std::slice::from_ref(&two)), None);
        assert_eq!(brief(&[two.clone(), two]), None);
        assert_eq!(brief(&[]), None);
    }

    #[test]
    fn folders_are_listed() {
        assert_eq!(
            says(json!({
                "type": "addDirectories",
                "directories": ["/work/one", "/work/\u{202E}two"],
                "destination": "session",
            })),
            "lets the agent work in /work/one and /work/⟨U+202E⟩two for the rest of the session"
        );
        assert_eq!(
            says(json!({
                "type": "removeDirectories",
                "directories": ["/work/one"],
                "destination": "userSettings",
            })),
            "no longer lets the agent work in /work/one in every project"
        );
    }

    #[test]
    fn rules_are_put_in_plain_words() {
        let rule = |tool: &str, content: Value, behavior: &str, destination: &str| {
            says(json!({
                "type": "addRules",
                "rules": [{ "toolName": tool, "ruleContent": content }],
                "behavior": behavior,
                "destination": destination,
            }))
        };
        assert_eq!(
            rule("Bash", json!("npm test:*"), "allow", "localSettings"),
            "allows commands that start with \"npm test\" without asking in this project"
        );
        assert_eq!(
            rule("Bash", json!("git push *"), "allow", "session"),
            "allows commands that start with \"git push\" without asking for the rest of the session"
        );
        assert_eq!(
            rule("Bash", json!("ls -la"), "allow", "projectSettings"),
            "allows the command \"ls -la\" without asking in this project for everyone who works on it"
        );
        assert_eq!(
            rule("Read", json!("//etc/**"), "allow", "userSettings"),
            "allows Read for \"//etc/**\" without asking in every project"
        );
        assert_eq!(
            rule("mcp__mail__send", Value::Null, "allow", "localSettings"),
            "allows every use of Mail: send without asking in this project"
        );
        assert_eq!(
            rule("Bash", Value::Null, "deny", "session"),
            "refuses every use of Bash for the rest of the session"
        );
        assert_eq!(
            rule("Bash", Value::Null, "ask", "session"),
            "asks each time about every use of Bash for the rest of the session"
        );
    }

    #[test]
    fn rules_that_go_or_change_say_so() {
        let change = |kind: &str| {
            says(json!({
                "type": kind,
                "rules": [{ "toolName": "Read" }, { "toolName": "Bash", "ruleContent": "ls" }],
                "behavior": "allow",
                "destination": "session",
            }))
        };
        assert_eq!(
            change("removeRules"),
            "takes back the rule for every use of Read and the command \"ls\" for the rest of the session"
        );
        assert_eq!(
            change("replaceRules"),
            "replaces the earlier rules: allows every use of Read and the command \"ls\" without asking for the rest of the session"
        );
    }

    #[test]
    fn what_usta_cannot_read_is_not_passed_over_in_silence() {
        assert_eq!(meaning(&[]), [ONCE]);
        assert_eq!(
            says(json!({ "type": "setSandbox", "enabled": false })),
            "changes a permission setting Usta does not know, setSandbox"
        );
        assert_eq!(
            says(json!("odd")),
            "changes a permission setting Usta does not know"
        );
        let both = meaning(&[
            json!({ "type": "setMode", "mode": "acceptEdits", "destination": "session" }),
            json!({ "type": "addDirectories", "directories": ["/tmp/x"], "destination": "session" }),
        ]);
        assert_eq!(both.len(), 2);
    }
}
