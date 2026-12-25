use super::Settings;
use super::migration::names_this_mac;
use super::seen::looks as only_looks_at;
use super::unwrapped::past_flags;
use crate::shell_steps::Step;
use crate::wish::Act;
use crate::wish::call::Call;

const VALUED: [&str; 10] = [
    "--config",
    "-c",
    "--context",
    "-H",
    "--host",
    "-l",
    "--log-level",
    "--tlscacert",
    "--tlscert",
    "--tlskey",
];
const VALUED_IN_COMPOSE: [&str; 10] = [
    "-f",
    "--file",
    "-p",
    "--project-name",
    "--project-directory",
    "--profile",
    "--env-file",
    "--ansi",
    "--progress",
    "--parallel",
];
const VALUED_IN_EXEC: [&str; 16] = [
    "-e",
    "--env",
    "--env-file",
    "-u",
    "--user",
    "-w",
    "--workdir",
    "--index",
    "--name",
    "--entrypoint",
    "--network",
    "-v",
    "--volume",
    "-p",
    "--publish",
    "--platform",
];
const ON_THIS_MAC: [&str; 5] = [
    "default",
    "desktop-linux",
    "orbstack",
    "colima",
    "rancher-desktop",
];
const LOOKS: [&str; 12] = [
    "ps", "logs", "stats", "images", "inspect", "version", "info", "port", "top", "diff", "events",
    "history",
];
const LOOKS_IN_COMPOSE: [&str; 9] = [
    "ps", "logs", "ls", "images", "top", "config", "version", "port", "events",
];
const HAS_VERBS: [&str; 6] = [
    "image",
    "container",
    "volume",
    "network",
    "system",
    "context",
];

pub(super) fn after<'a>(call: Call<'a>, valued: &[&str]) -> Option<Call<'a>> {
    let at = past_flags(call.all, valued, 0);
    call.all.get(at)?;
    Some(call.after(at + 1))
}

fn led(call: Call<'_>) -> Option<Call<'_>> {
    match call.program {
        "docker" | "podman" => after(call, &VALUED),
        "docker-compose" => Some(Call {
            program: "compose",
            all: call.all,
        }),
        _ => None,
    }
}

pub(super) fn act(call: Call<'_>) -> Option<Act> {
    let led = led(call)?;
    let does = led.rest().first().copied().unwrap_or_default();
    let forces = led.has(&["--force"]) || led.has_letter('f');
    let is_final = match (led.program, does) {
        ("volume", "rm" | "remove" | "prune") | ("system" | "container", "prune") => true,
        ("container", "rm" | "remove") | ("rm", _) => forces,
        ("compose", _) => {
            let does = after(led, &VALUED_IN_COMPOSE)?;
            let with_data = does.has(&["--volumes"]) || does.has_letter('v');
            does.program == "down" && with_data
        }
        _ => false,
    };
    is_final.then_some(Act::DeleteContainers)
}

fn does(led: Call<'_>) -> Option<Call<'_>> {
    match led.program {
        "compose" => after(led, &VALUED_IN_COMPOSE),
        _ => Some(led),
    }
}

pub(super) fn runs_inside(call: Call<'_>) -> Option<&[String]> {
    let does = does(led(call)?)?;
    if !matches!(does.program, "exec" | "run") {
        return None;
    }
    let named = past_flags(does.all, &VALUED_IN_EXEC, 0);
    does.all.get(named + 1..)
}

pub(super) fn looks(call: Call<'_>, depth: usize) -> bool {
    let Some(led) = led(call) else {
        return false;
    };
    let Some(does) = does(led) else {
        return false;
    };
    let what = does.rest().first().copied().unwrap_or_default();
    match (led.program, does.program) {
        (_, "exec") => {
            runs_inside(call).is_some_and(|words| only_looks_at(&Step::of(words), depth + 1))
        }
        ("compose", does) => LOOKS_IN_COMPOSE.contains(&does),
        (_, does) if HAS_VERBS.contains(&does) => {
            matches!(what, "ls" | "list" | "inspect" | "df" | "info" | "show")
        }
        (_, does) => LOOKS.contains(&does),
    }
}

pub(super) fn on_another_machine(call: Call<'_>, settings: &Settings) -> Option<Act> {
    let led = led(call)?;
    let is_about_this_mac = matches!(led.program, "context" | "login" | "logout" | "help");
    let changes = is_far(call, settings) && !is_about_this_mac && !looks(call, 0);
    changes.then_some(Act::ChangeOnAServer)
}

pub(super) fn is_far(call: Call<'_>, settings: &Settings) -> bool {
    if !matches!(call.program, "docker" | "podman" | "docker-compose") {
        return false;
    }
    let ends = past_flags(call.all, &VALUED, 0).min(call.all.len());
    let all = call.all.get(..ends).unwrap_or_default();
    let led = Call { all, ..call };
    let set = |name: &str| settings.get(name).map(String::as_str);
    let host = led.value_of(Some('H'), &["--host"]);
    let context = led.value_of(Some('c'), &["--context"]);
    let host = host.or_else(|| set("DOCKER_HOST"));
    let context = context.or_else(|| set("DOCKER_CONTEXT"));
    host.is_some_and(|host| !is_on_this_mac(host))
        || context.is_some_and(|name| !ON_THIS_MAC.contains(&name))
}

fn is_on_this_mac(host: &str) -> bool {
    let is_a_socket =
        host.is_empty() || host.starts_with("unix://") || host.starts_with("npipe://");
    is_a_socket || names_this_mac(host)
}
