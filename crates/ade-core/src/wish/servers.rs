use super::act::Act;
use super::call::Call;
use super::step::Found;

const REMOVES: [&str; 5] = ["rm", "rmi", "prune", "kill", "down"];
const LOOKS: [&str; 7] = ["ps", "images", "logs", "inspect", "ls", "stats", "version"];
const STARTS: [&str; 6] = ["run", "up", "start", "restart", "pull", "create"];
const DOCKER_VALUES: [&str; 8] = [
    "-f",
    "--file",
    "-p",
    "--project-name",
    "--profile",
    "--env-file",
    "--context",
    "-H",
];
const DESTROYS: [&str; 4] = ["destroy", "rm", "remove", "delete"];

pub(super) fn act(call: Call<'_>) -> Option<Found> {
    let rest = call.rest();
    let sub = rest.first().copied().unwrap_or_default();
    let known = match call.program {
        "docker" | "docker-compose" | "podman" => docker(call),
        "terraform" => match sub {
            "apply" if call.has(&["-destroy", "--destroy"]) => Some(Act::DeleteOnAServer),
            "apply" => Some(Act::Deploy),
            "destroy" => Some(Act::DeleteOnAServer),
            "plan" | "show" | "validate" => Some(Act::LookThroughFolders),
            _ => None,
        },
        "kubectl" => match sub {
            "get" | "describe" | "logs" => Some(Act::LookThroughFolders),
            "apply" | "rollout" => Some(Act::Deploy),
            "delete" => Some(Act::DeleteOnAServer),
            _ => None,
        },
        "vercel" | "netlify" | "fly" | "flyctl" | "firebase" => {
            let destroys = rest.iter().any(|word| DESTROYS.contains(word));
            match destroys {
                true => Some(Act::DeleteOnAServer),
                false if sub == "deploy" || (call.program == "vercel" && sub.is_empty()) => {
                    Some(Act::Deploy)
                }
                false => None,
            }
        }
        "prisma" => match (sub, rest.contains(&"reset")) {
            (_, true) => Some(Act::DeleteData),
            _ if call.has(&["--force-reset", "--accept-data-loss"]) => Some(Act::DeleteData),
            ("migrate" | "db", _) => Some(Act::ChangeDatabase),
            _ => None,
        },
        "alembic" => {
            matches!(sub, "upgrade" | "downgrade" | "stamp").then_some(Act::ChangeDatabase)
        }
        "goose" => Some(match rest.contains(&"reset") {
            true => Act::DeleteData,
            false => Act::ChangeDatabase,
        }),
        "rails" | "rake" => match sub {
            "db:migrate" | "db:rollback" => Some(Act::ChangeDatabase),
            "db:drop" | "db:reset" | "db:purge" => Some(Act::DeleteData),
            "s" | "server" if call.program == "rails" => Some(Act::Serve),
            "test" => Some(Act::Test),
            _ => None,
        },
        "vite" | "next" | "flask" => match sub {
            "build" => Some(Act::Build),
            "lint" => Some(Act::CheckCode),
            "" | "dev" | "start" | "preview" | "serve" | "run" => Some(Act::Serve),
            _ => None,
        },
        "adb" => rest.contains(&"install").then_some(Act::RunOnDevice),
        "xcrun" => {
            let runs = matches!(rest.as_slice(), ["simctl", "install" | "launch", ..]);
            runs.then_some(Act::RunOnDevice)
        }
        _ => return None,
    };
    Some(known.into())
}

fn docker(call: Call<'_>) -> Option<Act> {
    let rest = call.without_values_of(&DOCKER_VALUES);
    let rest = match rest.as_slice() {
        ["compose", rest @ ..] => rest,
        rest => rest,
    };
    let does = rest.first().copied()?;
    if does == "exec" {
        return None;
    }
    if call.rest().iter().any(|word| REMOVES.contains(word)) {
        return Some(Act::DeleteContainers);
    }
    Some(match does {
        "stop" => Act::StopPrograms,
        "push" => Act::Deploy,
        "build" => Act::Build,
        looks if LOOKS.contains(&looks) => Act::LookThroughFolders,
        starts if STARTS.contains(&starts) => Act::StartContainers,
        _ => return None,
    })
}
