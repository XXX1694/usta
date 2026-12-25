use super::act::Act;
use super::call::{Call, Ground};
use super::step::Found;

const READERS: [&str; 15] = [
    "cat", "head", "tail", "less", "wc", "stat", "jq", "file", "nl", "cut", "sort", "uniq", "tr",
    "diff", "bat",
];
const FIND_WRITES: [&str; 9] = [
    "-exec",
    "-execdir",
    "-ok",
    "-okdir",
    "-fprint",
    "-fprint0",
    "-fprintf",
    "-fls",
    "-files0-from",
];
const SED_READS: [&str; 6] = ["-n", "-nE", "-En", "-nr", "-E", "-r"];
const QUERIES: [&str; 5] = ["psql", "mysql", "sqlite3", "redis-cli", "mongosh"];
const DELETES: [&str; 7] = [
    "drop",
    "delete",
    "truncate",
    "flushall",
    "flushdb",
    "remove",
    "deletemany",
];
const SENDS: [&str; 10] = [
    "--data",
    "--data-raw",
    "--data-binary",
    "--data-urlencode",
    "--json",
    "--form",
    "--form-string",
    "--upload-file",
    "--url-query",
    "--data-ascii",
];
const WGET_SENDS: [&str; 5] = [
    "--post-data",
    "--post-file",
    "--body-data",
    "--body-file",
    "--method",
];
const ASKS_ONLY: [&str; 2] = ["GET", "HEAD"];

pub(super) fn act(call: Call<'_>, ground: Ground<'_>) -> Option<Found> {
    let rest = call.rest();
    let sub = rest.first().copied().unwrap_or_default();
    let act = match call.program {
        "sort" if call.has_letter('o') || call.has(&["--output"]) => Act::ChangeFiles,
        "uniq" if rest.len() > 1 => Act::ChangeFiles,
        "bat" if call.has(&["--pager"]) => return Some(Found::Unknown),
        program if READERS.contains(&program) => Act::ReadFiles,
        "tree" if call.has_letter('o') => Act::ChangeFiles,
        "ls" | "tree" | "du" | "df" => Act::LookThroughFolders,
        "grep" | "rg" | "ag" if call.has(&["--pre", "--pager"]) => return Some(Found::Unknown),
        "grep" | "rg" | "ag" => Act::SearchFiles,
        "find" => return Some(find(call, ground).into()),
        "sed" => return Some(sed(call).into()),
        "printenv" | "security" => Act::ReadSecrets,
        "env" if call.all.is_empty() => Act::ReadSecrets,
        "rm" | "unlink" | "rmdir" => delete(call, ground),
        "mkdir" => Act::CreateFolder,
        "cp" | "ditto" => Act::CopyFiles,
        "mv" => Act::MoveFiles,
        "ln" => Act::LinkFile,
        "touch" | "tee" | "patch" | "truncate" => Act::ChangeFiles,
        "chmod" | "chown" => Act::ChangeRights,
        "kill" | "pkill" | "killall" => Act::StopPrograms,
        "open" => Act::OpenThing,
        "launchctl" | "crontab" | "scutil" | "pmset" => Act::ChangeMac,
        "defaults" if matches!(sub, "write" | "delete") => Act::ChangeMac,
        "dd" if call.all.iter().any(|word| word.starts_with("of=/dev/")) => Act::EraseDisk,
        "diskutil" if rest.iter().any(|word| erases(word)) => Act::EraseDisk,
        program if program.starts_with("mkfs") || program.starts_with("newfs") => Act::EraseDisk,
        "ssh" | "scp" | "sftp" => Act::AnotherComputer,
        "rsync" if rest.iter().any(|word| is_a_host(word)) => Act::AnotherComputer,
        "rsync" if call.flags().any(|flag| flag.starts_with("--delete")) => Act::DeleteFolder,
        "rsync" if call.has(&["--remove-source-files"]) => Act::DeleteFiles,
        "rsync" => Act::CopyFiles,
        "curl" => return Some(curl(call).into()),
        "wget" if call.has(&WGET_SENDS) => Act::SendData,
        "wget" => Act::Download,
        "dropdb" => Act::DeleteData,
        program if QUERIES.contains(&program) => match deletes(call) {
            true => Act::DeleteData,
            false => Act::AskDatabase,
        },
        _ => return None,
    };
    Some(Found::Does(act))
}

fn erases(word: &str) -> bool {
    let word = word.to_lowercase();
    [
        "erase",
        "partition",
        "reformat",
        "delete",
        "zero",
        "secureerase",
    ]
    .iter()
    .any(|act| word.starts_with(act))
}

fn is_a_host(word: &str) -> bool {
    let is_named = |letter: char| letter.is_ascii_alphanumeric() || "_.@-".contains(letter);
    word.split_once(':')
        .is_some_and(|(host, _)| !host.is_empty() && host.chars().all(is_named))
}

fn deletes(call: Call<'_>) -> bool {
    let said = call.all.join(" ").to_lowercase();
    said.split(|letter: char| !(letter.is_alphanumeric() || letter == '_'))
        .any(|word| DELETES.contains(&word))
}

fn find(call: Call<'_>, ground: Ground<'_>) -> Option<Act> {
    if call.has(&FIND_WRITES) {
        return None;
    }
    if !call.has(&["-delete"]) {
        return Some(Act::LookThroughFolders);
    }
    let from = call.all.iter().take_while(|word| !word.starts_with('-'));
    let mut from = from.map(String::as_str).peekable();
    let is_outside = match from.peek() {
        None => ground.is_left,
        Some(_) => from.any(|path| ground.is_outside(path)),
    };
    Some(match is_outside {
        true => Act::DeleteOutside,
        false => Act::DeleteFolder,
    })
}

fn sed(call: Call<'_>) -> Option<Act> {
    if call.has(&["--in-place"]) || call.has_letter('i') || call.has_letter('I') {
        return Some(Act::ChangeFiles);
    }
    let rest = call.rest();
    let only_prints = rest.first()?.strip_suffix('p').is_some_and(|lines| {
        lines
            .chars()
            .all(|sign| sign.is_ascii_digit() || matches!(sign, ',' | '$' | ' '))
    });
    let is_plain = call.flags().all(|flag| SED_READS.contains(&flag));
    (only_prints && is_plain && call.has_letter('n')).then_some(Act::ReadFiles)
}

fn delete(call: Call<'_>, ground: Ground<'_>) -> Act {
    let rest = call.rest();
    let is_outside = match rest.is_empty() {
        true => ground.is_left,
        false => rest.iter().any(|path| ground.is_outside(path)),
    };
    let is_whole = call.program == "rmdir"
        || call.has(&["--recursive"])
        || call.has_letter('r')
        || call.has_letter('R');
    match (is_outside, is_whole) {
        (true, _) => Act::DeleteOutside,
        (_, true) => Act::DeleteFolder,
        _ => Act::DeleteFiles,
    }
}

fn after<'a>(call: Call<'a>, letter: char, long: &[&str]) -> Option<&'a str> {
    let mut words = call.all.iter().map(String::as_str);
    while let Some(word) = words.next() {
        if let Some((name, value)) = word.split_once('=')
            && long.contains(&name)
        {
            return Some(value);
        }
        if long.contains(&word) {
            return words.next();
        }
        let short = word
            .strip_prefix('-')
            .filter(|short| !short.starts_with('-'));
        if let Some((_, value)) = short.and_then(|short| short.split_once(letter)) {
            return match value.is_empty() {
                true => words.next(),
                false => Some(value),
            };
        }
    }
    None
}

fn curl(call: Call<'_>) -> Option<Act> {
    if call.has(&["--config"]) || call.has_letter('K') {
        return None;
    }
    let method = after(call, 'X', &["--request"]);
    let sends = call.has(&SENDS)
        || ['d', 'F', 'T']
            .iter()
            .any(|letter| call.has_letter(*letter))
        || method.is_some_and(|method| !ASKS_ONLY.contains(&method));
    Some(if sends { Act::SendData } else { Act::Download })
}

pub(super) fn saved_as(call: Call<'_>) -> Option<&str> {
    match call.program {
        "curl" => after(call, 'o', &["--output", "--output-dir"]),
        _ => after(call, 'O', &["--output-document"])
            .or_else(|| after(call, 'P', &["--directory-prefix"])),
    }
}
