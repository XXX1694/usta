use super::on_server::first_after;
use super::unwrapped::{Inner, begin, inner, last_part};
use crate::shell_steps::{Step, steps};
use crate::wish::call::Call;

const NOWHERE: [&str; 3] = ["/dev/null", "/dev/stdout", "/dev/stderr"];
const LOOKS: [&str; 36] = [
    "cat", "tail", "head", "less", "grep", "egrep", "fgrep", "zgrep", "zcat", "ls", "stat", "df",
    "du", "free", "uptime", "ps", "cd", "pwd", "echo", "printf", "wc", "cut", "tr", "whoami", "id",
    "uname", "which", "nproc", "true", "test", "[", "for", "done", "fi", "sleep", "w",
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
const VALUED_IN_DOCKER: [&str; 6] = ["-c", "--context", "-H", "--host", "-l", "--log-level"];
const VALUED_IN_COMPOSE: [&str; 6] = [
    "-f",
    "--file",
    "-p",
    "--project-name",
    "--profile",
    "--env-file",
];

pub(super) fn only_looks(command: &str) -> bool {
    steps(command).is_some_and(|steps| !steps.is_empty() && steps.iter().all(looks))
}

fn looks(step: &Step) -> bool {
    let writes = step
        .writes
        .iter()
        .any(|path| !NOWHERE.contains(&path.as_str()));
    if writes || !step.given.is_empty() {
        return false;
    }
    let Some((program, all)) = begin(&step.words).words.split_first() else {
        return false;
    };
    let call = Call {
        program: last_part(program),
        all,
    };
    match inner(call, &[]) {
        Inner::Script(script) => only_looks(&script),
        Inner::Words(_) => false,
        Inner::Itself => is_a_look(call),
    }
}

fn is_a_look(call: Call<'_>) -> bool {
    match call.program {
        program if LOOKS.contains(&program) => true,
        "rg" => !call.has(&["--pre"]),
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
        "docker" | "podman" => match first_after(call, &VALUED_IN_DOCKER) {
            "ps" | "logs" | "stats" => true,
            "compose" => {
                let rest = call.without_values_of(&VALUED_IN_COMPOSE);
                matches!(rest.as_slice(), ["compose", "ps" | "logs", ..])
            }
            _ => false,
        },
        "kubectl" => matches!(
            first_after(call, &VALUED_IN_KUBECTL),
            "get" | "describe" | "logs" | "top"
        ),
        _ => false,
    }
}
