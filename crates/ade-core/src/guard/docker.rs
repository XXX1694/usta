use super::unwrapped::past_flags;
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
const ON_THIS_MAC: [&str; 4] = ["default", "desktop-linux", "orbstack", "colima"];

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

pub(super) fn runs_inside(call: Call<'_>) -> Option<&[String]> {
    let led = led(call)?;
    let does = match led.program {
        "compose" => after(led, &VALUED_IN_COMPOSE)?,
        _ => led,
    };
    if !matches!(does.program, "exec" | "run") {
        return None;
    }
    let named = past_flags(does.all, &VALUED_IN_EXEC, 0);
    does.all.get(named + 1..)
}

pub(super) fn is_far(call: Call<'_>) -> bool {
    let is_docker = matches!(call.program, "docker" | "podman");
    let ends = past_flags(call.all, &VALUED, 0).min(call.all.len());
    let all = call.all.get(..ends).unwrap_or_default();
    let led = Call { all, ..call };
    let host = led.value_of(Some('H'), &["--host"]);
    let context = led.value_of(Some('c'), &["--context"]);
    is_docker
        && (host.is_some_and(|host| !is_a_socket(host))
            || context.is_some_and(|name| !ON_THIS_MAC.contains(&name)))
}

pub(super) fn is_a_socket(host: &str) -> bool {
    host.is_empty() || host.starts_with("unix://") || host.starts_with("npipe://")
}
