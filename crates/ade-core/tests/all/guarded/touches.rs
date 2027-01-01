use ade_core::guard::foreign::{Touch, is_quiet, touch_of};
use ade_core::wish::Wish;
use ade_words::{Tongue, here};

const NAMES: &str = include_str!("touches.tsv");
const CHANGE: [&str; 42] = [
    "mark",
    "drop",
    "rename",
    "clear",
    "reset",
    "replace",
    "destroy",
    "purge",
    "pay",
    "put",
    "set",
    "move",
    "merge",
    "close",
    "open",
    "assign",
    "archive",
    "approve",
    "cancel",
    "revoke",
    "rotate",
    "restore",
    "run",
    "execute",
    "trigger",
    "start",
    "stop",
    "kill",
    "commit",
    "push",
    "deploy",
    "apply",
    "import",
    "export",
    "upload",
    "sync",
    "invite",
    "share",
    "subscribe",
    "unsubscribe",
    "enable",
    "disable",
];
const SPELLED_ODDLY: [&str; 12] = [
    "",
    "_",
    "GETISSUE",
    "SEARCHREPLACE",
    "getXMLDelete",
    "listS3Put",
    "get_d\u{435}lete_all",
    "g\u{435}t_issue",
    "get_issu\u{435}",
    "list_\u{440}urge",
    "get_de\u{200b}lete_all",
    "get\u{202e}_issue",
];

fn titled(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().map(|first| first.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

fn spellings(name: &str) -> Vec<String> {
    let words: Vec<&str> = name.split('_').collect();
    let pascal: String = words.iter().map(|word| titled(word)).collect();
    let camel = format!("{}{}", words[0], &pascal[words[0].len()..]);
    vec![
        name.to_owned(),
        words.join("-"),
        words.join("."),
        camel,
        pascal,
        name.to_uppercase(),
    ]
}

const BEHIND_ITS_SERVER: [(&str, &str, &str); 16] = [
    ("slack", "slack_list_channels", "reads"),
    ("Slack", "slack_get_users", "reads"),
    ("claude_ai_Slack", "slack_search_messages", "reads"),
    ("claude.ai Slack", "slack_list_channels", "reads"),
    ("notion", "notion_search", "reads"),
    ("notion", "notion_get_users", "reads"),
    ("google-drive", "google_drive_search_files", "reads"),
    ("slack", "slack_slack_list_channels", "reads"),
    ("github", "slack_list_channels", "may"),
    ("", "slack_list_channels", "may"),
    ("slack", "slack_delete_message", "changes"),
    ("slack", "slack_list_and_delete", "may"),
    ("slack", "slack", "may"),
    ("delete", "delete_get_all", "may"),
    ("list", "list_delete_all", "may"),
    ("get", "get_issue", "reads"),
];

fn told(touch: Touch) -> &'static str {
    match touch {
        Touch::Reads => "reads",
        Touch::Changes => "changes",
        Touch::Unsaid => "may",
    }
}

#[test]
fn a_name_reads_only_when_it_begins_with_a_look_and_names_no_change() {
    let mut wrong = Vec::new();
    for row in NAMES.lines() {
        let (wanted, name) = row.split_once('\t').unwrap();
        for spelled in spellings(name) {
            let said = told(touch_of("", &spelled));
            if said != wanted {
                wrong.push(format!("{spelled}: {said}, wanted {wanted}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn no_verb_of_change_after_a_look_reads() {
    for verb in CHANGE {
        for name in [format!("get_{verb}_all"), format!("search_{verb}")] {
            for spelled in spellings(&name) {
                assert_ne!(touch_of("", &spelled), Touch::Reads, "{spelled}");
            }
        }
    }
}

#[test]
fn the_name_of_its_own_server_in_front_of_a_tool_says_nothing() {
    let mut wrong = Vec::new();
    for (server, name, wanted) in BEHIND_ITS_SERVER {
        for spelled in spellings(name) {
            let said = told(touch_of(server, &spelled));
            if said != wanted {
                wrong.push(format!("{spelled} of {server}: {said}, wanted {wanted}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let _here = here(Tongue::English);
    let said = |tool: &str| Wish::of_request(tool, "").abroad().unwrap().said();
    assert_eq!(
        said("mcp__slack__slack_list_channels"),
        "By its name it reads from the MCP server Slack."
    );
    assert_eq!(
        said("mcp__claude_ai_Slack__slack_search_messages"),
        "By its name it reads from the MCP server Slack."
    );
    assert_eq!(
        said("mcp__github__slack_list_channels"),
        "May change data on the MCP server GitHub. Other people can read it there."
    );
}

#[test]
fn a_name_that_is_spelled_oddly_never_reads() {
    for name in SPELLED_ODDLY {
        assert_eq!(touch_of("", name), Touch::Unsaid, "{name:?}");
    }
}

#[test]
fn the_card_says_that_a_read_is_told_by_the_name() {
    let said = |tool: &str| Wish::of_request(tool, "").abroad().unwrap().said();
    let _here = here(Tongue::English);
    assert_eq!(
        said("mcp__github__mark_all_notifications_read"),
        "May change data on the MCP server GitHub. Other people can read it there."
    );
    assert_eq!(
        said("mcp__postgres__drop_view"),
        "May change data on the MCP server Postgres."
    );
    for (tongue, by_the_name) in [
        (
            Tongue::English,
            "By its name it reads from the MCP server GitHub.",
        ),
        (
            Tongue::Russian,
            "Судя по названию, читает с MCP-сервера GitHub.",
        ),
        (
            Tongue::Kazakh,
            "Атауына қарағанда, GitHub MCP серверінен деректерді оқиды.",
        ),
    ] {
        let _here = here(tongue);
        assert_eq!(said("mcp__github__get_issue"), by_the_name);
    }
}

#[test]
fn a_read_by_the_name_does_not_make_usta_quiet() {
    assert_eq!(touch_of("web", "fetch_page"), Touch::Reads);
    assert!(!is_quiet("mcp__web__fetch_page"), "asked as before");
}
