use super::DOES_MORE;

const LOOKS_FIRST: [&str; 12] = [
    "count", "describe", "fetch", "find", "get", "list", "lookup", "read", "retrieve", "search",
    "show", "view",
];
const CHANGES_TOO: [&str; 108] = [
    "abort",
    "accept",
    "ack",
    "acknowledge",
    "acquire",
    "alter",
    "append",
    "attach",
    "ban",
    "bump",
    "buy",
    "cancel",
    "checkout",
    "claim",
    "clean",
    "clear",
    "click",
    "clone",
    "commit",
    "complete",
    "configure",
    "confirm",
    "connect",
    "consume",
    "copy",
    "decline",
    "decrement",
    "deny",
    "dequeue",
    "destroy",
    "detach",
    "disable",
    "disconnect",
    "dismiss",
    "dispatch",
    "drop",
    "duplicate",
    "enable",
    "enqueue",
    "erase",
    "export",
    "extend",
    "fill",
    "finish",
    "flush",
    "grant",
    "hide",
    "increment",
    "install",
    "invoke",
    "join",
    "kick",
    "kill",
    "launch",
    "leave",
    "lock",
    "mark",
    "migrate",
    "modify",
    "mute",
    "navigate",
    "notify",
    "open",
    "overwrite",
    "patch",
    "pause",
    "pay",
    "pop",
    "press",
    "purge",
    "push",
    "put",
    "react",
    "rebase",
    "reboot",
    "register",
    "reject",
    "rename",
    "reopen",
    "replace",
    "reset",
    "restart",
    "restore",
    "resume",
    "retry",
    "revert",
    "revoke",
    "rotate",
    "schedule",
    "shift",
    "snooze",
    "stop",
    "subscribe",
    "sync",
    "take",
    "terminate",
    "toggle",
    "trash",
    "truncate",
    "unassign",
    "undo",
    "uninstall",
    "unlink",
    "unlock",
    "unshift",
    "unsubscribe",
    "upsert",
    "wipe",
];
const JOINS: [&str; 3] = ["and", "or", "then"];
const JOINS_BEFORE_A_VERB: &str = "with";

fn is_a_look(word: &str) -> bool {
    LOOKS_FIRST.contains(&word)
}

fn is_a_change(word: &str) -> bool {
    DOES_MORE.contains(&word) || CHANGES_TOO.contains(&word)
}

fn is_spelled_plainly(name: &str) -> bool {
    name.chars()
        .all(|letter| letter.is_ascii_graphic() || letter == ' ')
}

pub(super) fn spelled(name: &str) -> Vec<String> {
    let letters: Vec<char> = name.chars().collect();
    let mut words = vec![String::new()];
    for (at, letter) in letters.iter().copied().enumerate() {
        if !letter.is_alphanumeric() {
            words.push(String::new());
            continue;
        }
        let before = at.checked_sub(1).and_then(|at| letters.get(at)).copied();
        let after = letters.get(at + 1).copied();
        let ends_a_word = before.is_some_and(|before| before.is_lowercase() || before.is_numeric());
        let ends_capitals =
            before.is_some_and(char::is_uppercase) && after.is_some_and(char::is_lowercase);
        if letter.is_uppercase() && (ends_a_word || ends_capitals) {
            words.push(String::new());
        }
        if let Some(word) = words.last_mut() {
            word.extend(letter.to_lowercase());
        }
    }
    words.retain(|word| !word.is_empty());
    words
}

pub(super) fn only_reads(name: &str, words: &[String]) -> bool {
    let Some((first, rest)) = words.split_first() else {
        return false;
    };
    if !is_spelled_plainly(name) || !is_a_look(first) {
        return false;
    }
    let does_more = |(at, word): (usize, &String)| {
        let word = word.as_str();
        let next = rest.get(at + 1).map(String::as_str);
        let joins_a_verb = next.is_some_and(|next| is_a_look(next) || is_a_change(next));
        is_a_change(word) || JOINS.contains(&word) || (word == JOINS_BEFORE_A_VERB && joins_a_verb)
    };
    !rest.iter().enumerate().any(does_more)
}
