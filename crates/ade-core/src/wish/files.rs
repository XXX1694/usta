use super::act::Act;
use super::call::Call;
use super::ground::Ground;
use super::step::Found;
use super::things::looks_like_a_file;
use crate::guard::on_server;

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
const STARTED_BY_OPEN: [&str; 7] = [
    ".command",
    ".sh",
    ".tool",
    ".app",
    ".pkg",
    ".workflow",
    ".terminal",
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

pub(super) fn act(call: Call<'_>, ground: &Ground) -> Option<Found> {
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
        "ln" if call.has_letter('f') || call.has(&["--force"]) => return Some(Found::Unknown),
        "ln" => Act::LinkFile,
        "truncate" => Act::EmptyFiles,
        "touch" | "tee" | "patch" => Act::ChangeFiles,
        "rimraf" => delete(call, ground),
        "chmod" | "chown" => Act::ChangeRights,
        "kill" | "pkill" | "killall" => Act::StopPrograms,
        "open" if starts_a_program(call) => return Some(Found::Unknown),
        "open" => Act::OpenThing,
        "launchctl" | "crontab" | "scutil" | "pmset" => Act::ChangeMac,
        "defaults" if matches!(sub, "write" | "delete") => Act::ChangeMac,
        "dd" if call.all.iter().any(|word| word.starts_with("of=/dev/")) => Act::EraseDisk,
        "diskutil" if rest.iter().any(|word| erases(word)) => Act::EraseDisk,
        program if program.starts_with("mkfs") || program.starts_with("newfs") => Act::EraseDisk,
        "ssh" | "scp" | "sftp" => on_server::act(call, &[]).unwrap_or(Act::AnotherComputer),
        "rsync" if rest.iter().any(|word| is_a_host(word)) => {
            on_server::act(call, &[]).unwrap_or(Act::AnotherComputer)
        }
        "rsync" if call.flags().any(|flag| flag.starts_with("--delete")) => Act::DeleteFolder,
        "rsync" if call.has(&["--remove-source-files"]) => Act::DeleteFiles,
        "rsync" if call.has_letter('e') || call.has(&["--rsync-path"]) => {
            return Some(Found::Unknown);
        }
        "rsync" => Act::CopyFiles,
        "curl" => return Some(curl(call).into()),
        "wget" if call.has(&WGET_SENDS) => Act::SendData,
        "wget" if call.has(&["--input-file", "--execute"]) || call.has_letter('i') => {
            return Some(Found::Unknown);
        }
        "wget" => Act::Download,
        _ => return None,
    };
    Some(Found::Does(act))
}

fn starts_a_program(call: Call<'_>) -> bool {
    let runs = |word: &str| STARTED_BY_OPEN.iter().any(|end| word.ends_with(end));
    call.has(&["-a", "-b", "--args"]) || call.words().any(runs)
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

fn find(call: Call<'_>, ground: &Ground) -> Option<Act> {
    if call.has(&FIND_WRITES) {
        return None;
    }
    if !call.has(&["-delete"]) {
        return Some(Act::LookThroughFolders);
    }
    let how = |word: &&str| matches!(*word, "-L" | "-H" | "-P");
    let from = call.words().skip_while(how);
    let mut from = from.take_while(|word| !word.starts_with('-')).peekable();
    let is_outside = match from.peek() {
        None => ground.is_left(),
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

fn delete(call: Call<'_>, ground: &Ground) -> Act {
    let rest = call.rest();
    let is_outside = match rest.is_empty() {
        true => ground.is_left(),
        false => rest.iter().any(|path| ground.is_outside(path)),
    };
    let is_whole = matches!(call.program, "rmdir" | "rimraf")
        || call.has(&["--recursive"])
        || call.has_letter('r')
        || call.has_letter('R');
    match (is_outside, is_whole) {
        (true, _) => Act::DeleteOutside,
        (_, true) if rest.len() > 1 && rest.iter().any(|path| looks_like_a_file(path)) => {
            Act::DeleteFilesAndFolders
        }
        (_, true) => Act::DeleteFolder,
        _ => Act::DeleteFiles,
    }
}

fn curl(call: Call<'_>) -> Option<Act> {
    if call.has(&["--config"]) || call.has_letter('K') {
        return None;
    }
    let method = call.value_of(Some('X'), &["--request"]);
    let sends = call.has(&SENDS)
        || ['d', 'F', 'T']
            .iter()
            .any(|letter| call.has_letter(*letter))
        || method.is_some_and(|method| !ASKS_ONLY.contains(&method));
    Some(if sends { Act::SendData } else { Act::Download })
}

pub(super) fn saved_as(call: Call<'_>) -> Option<&str> {
    match call.program {
        "curl" => call.value_of(Some('o'), &["--output", "--output-dir"]),
        _ => call
            .value_of(Some('O'), &["--output-document"])
            .or_else(|| call.value_of(Some('P'), &["--directory-prefix"])),
    }
}

pub(crate) fn names_what_it_saves(call: Call<'_>) -> Vec<&str> {
    let is_named_by_the_address = match call.program {
        "curl" => call.has_letter('O') || call.has(&["--remote-name"]),
        _ => saved_as(call).is_none(),
    };
    let own = call.rest().into_iter().filter(|_| is_named_by_the_address);
    let own = own.map(|address| address.split(['?', '#']).next().unwrap_or(address));
    saved_as(call).into_iter().chain(own).collect()
}
