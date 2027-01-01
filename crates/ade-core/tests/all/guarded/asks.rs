use ade_core::guard::foreign::{Touch, is_quiet, touch_of};

const CHANGES_PLAINLY: [&str; 37] = [
    "drop",
    "destroy",
    "purge",
    "clear",
    "reset",
    "rename",
    "replace",
    "put",
    "pay",
    "mark",
    "revoke",
    "rotate",
    "kill",
    "cancel",
    "stop",
    "disable",
    "enable",
    "truncate",
    "wipe",
    "erase",
    "overwrite",
    "restore",
    "sync",
    "clone",
    "unlock",
    "unpin",
    "subscribe",
    "unsubscribe",
    "mute",
    "ban",
    "deny",
    "accept",
    "reject",
    "dismiss",
    "snooze",
    "buy",
    "withdraw",
];
const NOUNS_OF_READS: [&str; 17] = [
    "pull", "push", "patch", "fork", "lock", "pin", "star", "follow", "block", "grant", "schedule",
    "book", "order", "charge", "refund", "transfer", "deposit",
];
const READS_PEOPLE_USE: [&str; 11] = [
    "get_pull_request",
    "list_pull_requests",
    "get_pull_request_files",
    "get_pull_request_status",
    "get_pull_request_comments",
    "get_pull_request_reviews",
    "get_pull_request_diff",
    "get_pull_request_review_comments",
    "search_pull_requests",
    "API-get-block-children",
    "get_queue_schedule",
];

fn titled(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().map(|first| first.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

fn of_a_server(name: &str) -> String {
    format!("mcp__github__{name}")
}

#[test]
fn a_name_that_says_a_change_is_asked_about_although_it_also_looks() {
    let mut quiet = Vec::new();
    for verb in CHANGES_PLAINLY {
        for name in [
            format!("get_{verb}_all"),
            format!("{verb}_list"),
            format!("{verb}_all_notifications_read"),
            format!("list-and-{verb}"),
            format!("search{}", titled(verb)),
            format!("{verb}View"),
        ] {
            if is_quiet(&of_a_server(&name)) {
                quiet.push(name);
            }
        }
    }
    assert!(quiet.is_empty(), "nobody is asked about {quiet:?}");
    assert!(!is_quiet("mcp__github__mark_all_notifications_read"));
    assert!(!is_quiet("mcp__postgres__drop_view"));
    assert!(!is_quiet("mcp__gmail__mark_as_read"));
}

#[test]
fn a_read_with_a_noun_in_its_name_is_not_asked_about_anew() {
    for name in READS_PEOPLE_USE {
        assert!(is_quiet(&of_a_server(name)), "{name}");
    }
    for noun in NOUNS_OF_READS {
        for name in [
            format!("get_{noun}"),
            format!("list_{noun}_events"),
            format!("search{}History", titled(noun)),
        ] {
            assert!(is_quiet(&of_a_server(&name)), "{name}");
        }
    }
}

#[test]
fn a_name_that_neither_looks_nor_is_known_is_asked_about_as_before() {
    for name in [
        "update_pull_request_branch",
        "queue_put_queue_schedule",
        "frobnicate",
        "reorder",
    ] {
        assert!(!is_quiet(&of_a_server(name)), "{name}");
    }
}

#[test]
fn a_plain_verb_of_change_says_that_it_changes_unless_the_name_also_looks() {
    for verb in CHANGES_PLAINLY {
        let alone = format!("{verb}_thing");
        assert_eq!(touch_of("", &alone), Touch::Changes, "{alone}");
        let beside_a_look = format!("get_{verb}_thing");
        assert_eq!(
            touch_of("", &beside_a_look),
            Touch::Unsaid,
            "{beside_a_look}"
        );
    }
}
