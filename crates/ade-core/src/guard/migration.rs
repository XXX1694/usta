use super::Settings;
use super::docker::{is_a_socket, is_far, runs_inside};
use super::unwrapped::{begin, last_part, setting};
use crate::wish::Act;
use crate::wish::call::Call;

const VALUED: [&str; 14] = [
    "-path",
    "-database",
    "-source",
    "-lock-timeout",
    "-prefetch",
    "--path",
    "--database",
    "--source",
    "-dir",
    "-table",
    "-c",
    "-x",
    "-n",
    "--schema",
];
const ONLY_SAYS: [&str; 4] = ["--plan", "--check", "--sql", "--dry-run"];
const HERE: [&str; 5] = [
    "localhost",
    "127.0.0.1",
    "::1",
    "0.0.0.0",
    "host.docker.internal",
];
const HERE_AS: [&str; 3] = [".localhost", ".local", ".test"];
const ON_THE_DISK: [&str; 2] = ["sqlite", "file"];
const LIVE: [&str; 2] = ["production", "prod"];
const DOCKER_HOST: &str = "DOCKER_HOST";

pub(super) fn act(call: Call<'_>, settings: &Settings) -> Option<Act> {
    let inside = runs_inside(call);
    let words = inside.map(|words| begin(words).words);
    let within = words.and_then(<[String]>::split_first);
    let within = within.map(|(program, all)| Call {
        program: last_part(program),
        all,
    });
    let migrates = migrates(within.unwrap_or(call))?;
    let host = settings.get(DOCKER_HOST);
    let is_far = is_far(call) || inside.is_some() && host.is_some_and(|host| !is_a_socket(host));
    let is_elsewhere = is_far
        || is_said_to_be_elsewhere(call)
        || settings
            .values()
            .any(|value| is_live(value) || is_an_address_elsewhere(value));
    is_elsewhere.then_some(migrates)
}

fn migrates(call: Call<'_>) -> Option<Act> {
    if call.has(&ONLY_SAYS) {
        return None;
    }
    let rest = call.without_values_of(&VALUED);
    let says = |wanted: &[&str]| rest.iter().any(|word| wanted.contains(word));
    let changes = |goes_on: bool, goes_back: bool| match (goes_back, goes_on) {
        (true, _) => Some(Act::DeleteData),
        (_, true) => Some(Act::ChangeDatabase),
        _ => None,
    };
    match call.program {
        "prisma" => match rest.as_slice() {
            ["migrate", "deploy", ..] => Some(Act::ChangeDatabase),
            ["migrate", "reset", ..] => Some(Act::DeleteData),
            _ => None,
        },
        "alembic" => changes(says(&["upgrade"]), says(&["downgrade"])),
        "rails" | "rake" => changes(says(&["db:migrate"]), says(&["db:drop", "db:reset"])),
        "manage.py" => changes(rest.first() == Some(&"migrate"), false),
        "python" | "python3" => by_python(call),
        "goose" => changes(
            says(&["up", "up-to", "up-by-one"]),
            says(&["down", "down-to", "redo", "reset"]),
        ),
        "migrate" => changes(says(&["up"]), says(&["down", "drop"])),
        "flyway" => changes(says(&["migrate"]), says(&["clean"])),
        _ => None,
    }
}

fn by_python(call: Call<'_>) -> Option<Act> {
    if let Some(at) = call.words().position(|word| word == "-m") {
        let module = call.after(at + 2);
        return migrates(module).filter(|_| module.program == "alembic");
    }
    let rest = call.rest();
    let file = rest.first().copied().map(last_part)?;
    let migrates = file == "manage.py" && rest.get(1) == Some(&"migrate");
    migrates.then_some(Act::ChangeDatabase)
}

fn is_said_to_be_elsewhere(call: Call<'_>) -> bool {
    let mut follows_a_flag = false;
    call.words().any(|word| {
        let is_a_flag = word.starts_with('-');
        let after = std::mem::replace(&mut follows_a_flag, is_a_flag && !word.contains('='));
        let value = match word.split_once('=') {
            Some((_, value)) if is_a_flag || setting(word).is_some() => Some(value),
            _ => Some(word).filter(|_| after && !is_a_flag),
        };
        value.is_some_and(is_live) || is_an_address_elsewhere(word)
    })
}

fn is_live(value: &str) -> bool {
    let mut parts = value.split(|letter: char| !letter.is_ascii_alphanumeric());
    parts.any(|part| LIVE.iter().any(|name| part.eq_ignore_ascii_case(name)))
}

fn is_an_address_elsewhere(text: &str) -> bool {
    let mut hosts = text.split_whitespace().filter_map(host_in);
    hosts.any(|host| !is_here(host))
}

fn host_in(part: &str) -> Option<&str> {
    if let Some((scheme, address)) = part.split_once("://") {
        if ON_THE_DISK.iter().any(|name| scheme.ends_with(name)) {
            return None;
        }
        let place = address.split(['/', '?']).next()?;
        return without_a_port(place.rsplit('@').next()?);
    }
    if let Some((_, address)) = part.split_once("@tcp(") {
        return without_a_port(address.split(')').next()?);
    }
    let named = part.strip_prefix("host=").or(part.strip_prefix("--host="));
    named.and_then(without_a_port)
}

fn without_a_port(place: &str) -> Option<&str> {
    let host = match place.strip_prefix('[') {
        Some(rest) => rest.split(']').next()?,
        None => place.split(':').next()?,
    };
    Some(host).filter(|host| !host.is_empty() && !host.contains('$'))
}

fn is_here(host: &str) -> bool {
    HERE.contains(&host)
        || HERE_AS.iter().any(|end| host.ends_with(end))
        || !host.contains(['.', ':'])
}
