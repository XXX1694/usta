use super::act::Act;
use super::call::Call;
use super::step::Found;

const REMOVES: [&str; 5] = ["rm", "rmi", "prune", "kill", "down"];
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
const UNDOES: [&str; 4] = ["reset", "down", "down-to", "redo"];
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
            _ => None,
        },
        "kubectl" => match sub {
            "get" | "describe" if rest.iter().any(|word| word.contains("secret")) => {
                Some(Act::ReadSecrets)
            }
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
        "alembic" => match sub {
            "upgrade" | "stamp" => Some(Act::ChangeDatabase),
            "downgrade" => Some(Act::DeleteData),
            _ => None,
        },
        "goose" => Some(match rest.iter().any(|word| UNDOES.contains(word)) {
            true => Act::DeleteData,
            false => Act::ChangeDatabase,
        }),
        "rails" | "rake" => match sub {
            "db:migrate" => Some(Act::ChangeDatabase),
            "db:drop" | "db:reset" | "db:purge" | "db:rollback" => Some(Act::DeleteData),
            "s" | "server" if call.program == "rails" => Some(Act::Serve),
            "test" => Some(Act::Test),
            _ => None,
        },
        "vite" | "next" | "flask" => match served(call) {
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

pub(super) fn mounts<'a>(call: Call<'a>) -> impl Iterator<Item = &'a str> {
    let is_docker = matches!(call.program, "docker" | "podman");
    let words = call.all.windows(2).filter(move |_| is_docker);
    let apart = words.filter_map(|pair| {
        matches!(pair[0].as_str(), "-v" | "--volume").then_some(pair[1].as_str())
    });
    let joined = call.words().filter(move |_| is_docker);
    let joined = joined.filter_map(|word| {
        let bind = word.strip_prefix("--volume=").or(word.strip_prefix("-v"));
        let mount = word.split(',').find_map(|part| {
            let part = part.strip_prefix("--mount=").unwrap_or(part);
            part.strip_prefix("source=").or(part.strip_prefix("src="))
        });
        bind.or(mount).filter(|path| !path.is_empty())
    });
    apart
        .chain(joined)
        .map(|bind| bind.split_once(':').map_or(bind, |(host, _)| host))
        .filter(|host| host.contains('/') || host.starts_with(['~', '$', '.']))
}

fn served(call: Call<'_>) -> &str {
    let rest = call.without_values_of(&["--port", "-p", "--mode", "--app", "--hostname", "-H"]);
    rest.first().copied().unwrap_or_default()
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
        starts if STARTS.contains(&starts) => Act::StartContainers,
        _ => return None,
    })
}
