use super::DEEPEST;
use super::docker::{self, after};
use super::on_server::first_after;
use super::unwrapped::{Inner, begin, called, inner, setting};
use crate::shell_steps::{Step, steps};
use crate::wish::call::Call;

const NOWHERE: [&str; 3] = ["/dev/null", "/dev/stdout", "/dev/stderr"];
const LOOKS: [&str; 42] = [
    "cat", "tail", "head", "less", "grep", "egrep", "fgrep", "zgrep", "zcat", "ls", "stat", "df",
    "du", "free", "uptime", "ps", "cd", "pwd", "echo", "printf", "wc", "cut", "tr", "whoami", "id",
    "uname", "which", "nproc", "true", "test", "[", "for", "done", "fi", "sleep", "w", "lsof",
    "netstat", "vmstat", "iostat", "last", "jq",
];
const CHANGES_THE_JOURNAL: [&str; 7] = [
    "--vacuum",
    "--rotate",
    "--flush",
    "--sync",
    "--relinquish",
    "--smart-relinquish",
    "--setup-keys",
];
const VALUED_IN_SYSTEMCTL: [&str; 6] = ["-H", "-M", "-p", "-n", "-o", "-t"];
const VALUED_IN_KUBECTL: [&str; 10] = [
    "-n",
    "--namespace",
    "--context",
    "--cluster",
    "--kubeconfig",
    "--user",
    "-s",
    "--server",
    "--as",
    "--request-timeout",
];
const FIND_CHANGES: [&str; 9] = [
    "-delete", "-exec", "-execdir", "-ok", "-okdir", "-fprint", "-fprint0", "-fprintf", "-fls",
];
const TESTS_NGINX: [&str; 5] = ["-t", "-T", "-q", "-v", "-V"];

pub(super) fn only_looks(command: &str) -> bool {
    all_look(command, 0)
}

fn all_look(command: &str, depth: usize) -> bool {
    let steps = steps(command).filter(|steps| !steps.is_empty());
    steps.is_some_and(|steps| steps.iter().all(|step| looks(step, depth + 1)))
}

pub(super) fn looks(step: &Step, depth: usize) -> bool {
    let writes = step
        .writes
        .iter()
        .any(|path| !NOWHERE.contains(&path.as_str()));
    if depth > DEEPEST || writes || !step.given.is_empty() {
        return false;
    }
    if asks_where_it_is(&step.words) {
        return true;
    }
    let begun = begin(&step.words);
    let Some((program, all)) = begun.words.split_first() else {
        return !begun.settings.is_empty();
    };
    let call = Call {
        program: called(program),
        all,
    };
    match inner(call, &[]) {
        Inner::Script(script) => all_look(&script, depth),
        Inner::Words(_) => false,
        Inner::Itself => is_a_look(call, depth),
    }
}

fn asks_where_it_is(words: &[String]) -> bool {
    let is =
        |at: usize, known: &[&str]| words.get(at).is_some_and(|it| known.contains(&it.as_str()));
    is(0, &["command"]) && is(1, &["-v", "-V"])
}

fn is_a_range(script: &str) -> bool {
    let is_known = |sign: char| sign.is_ascii_digit() || matches!(sign, ',' | '$' | ';' | 'p');
    script.ends_with('p') && script.chars().all(is_known)
}

fn is_a_look(call: Call<'_>, depth: usize) -> bool {
    match call.program {
        program if LOOKS.contains(&program) => true,
        "rg" => !call.has(&["--pre"]),
        "find" => !call.has(&FIND_CHANGES),
        "sed" => {
            let only_prints = call.flags().all(|flag| flag == "-n") && call.has(&["-n"]);
            only_prints && call.rest().first().is_some_and(|script| is_a_range(script))
        }
        "git" => {
            let does = after(call, &["-C"]);
            does.is_some_and(|does| does.program == "status")
        }
        "nginx" => call.words().all(|word| TESTS_NGINX.contains(&word)) && !call.all.is_empty(),
        "crontab" => call.words().eq(["-l"]),
        "set" => {
            let is_a_switch = |word: &str| word.starts_with(['-', '+']) || word == "pipefail";
            !call.all.is_empty() && call.words().all(is_a_switch)
        }
        "export" => call.words().all(|word| setting(word).is_some()),
        "ss" => !call.has(&["--kill"]) && !call.has_letter('K'),
        "sort" => !call.has(&["--output"]) && !call.has_letter('o'),
        "uniq" => call.rest().len() < 2,
        "hostname" => call.all.is_empty(),
        "date" => {
            let only_shows = call.rest().iter().all(|word| word.starts_with('+'));
            only_shows && !call.has(&["--set"]) && !call.has_letter('s')
        }
        "journalctl" => {
            let changes = |flag: &str| CHANGES_THE_JOURNAL.iter().any(|it| flag.starts_with(it));
            !call.flags().any(changes)
        }
        "systemctl" => {
            let rest = call.without_values_of(&VALUED_IN_SYSTEMCTL);
            let verb = rest.first().copied().unwrap_or_default();
            matches!(verb, "status" | "show" | "cat" | "is-active" | "is-enabled")
                || verb.starts_with("list-")
        }
        "docker" | "podman" | "docker-compose" => docker::looks(call, depth),
        "kubectl" => matches!(
            first_after(call, &VALUED_IN_KUBECTL),
            "get" | "describe" | "logs" | "top" | "version" | "explain" | "cluster-info"
        ),
        _ => false,
    }
}
