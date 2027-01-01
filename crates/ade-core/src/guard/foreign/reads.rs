use super::DOES_MORE;

pub(super) const LOOKS_FIRST: [&str; 12] = [
    "count", "describe", "fetch", "find", "get", "list", "lookup", "read", "retrieve", "search",
    "show", "view",
];
const CHANGES_TOO: [&str; 73] = [
    "abort",
    "ack",
    "acknowledge",
    "acquire",
    "alter",
    "append",
    "attach",
    "bump",
    "checkout",
    "claim",
    "clean",
    "click",
    "commit",
    "complete",
    "configure",
    "confirm",
    "connect",
    "consume",
    "copy",
    "decline",
    "decrement",
    "dequeue",
    "detach",
    "disconnect",
    "dispatch",
    "duplicate",
    "enqueue",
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
    "launch",
    "leave",
    "lock",
    "migrate",
    "modify",
    "navigate",
    "notify",
    "open",
    "patch",
    "pause",
    "pop",
    "press",
    "push",
    "react",
    "rebase",
    "reboot",
    "register",
    "reopen",
    "restart",
    "resume",
    "retry",
    "revert",
    "schedule",
    "shift",
    "take",
    "terminate",
    "toggle",
    "trash",
    "unassign",
    "undo",
    "uninstall",
    "unlink",
    "unshift",
    "upsert",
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

pub(super) fn after_the_server<'a>(words: &'a [String], server: &str) -> &'a [String] {
    let own = spelled(server);
    let says_nothing = |word: &&String| {
        own.contains(word) && !is_a_look(word.as_str()) && !is_a_change(word.as_str())
    };
    let skipped = words.iter().take_while(says_nothing).count();
    &words[skipped..]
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
