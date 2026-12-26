use super::Settings;
use super::docker::{is_far, runs_inside};
use super::unwrapped::{begin, called, last_part, setting};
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
const LIVE: [&str; 3] = ["production", "prod", "prd"];
const OF_A_DATABASE: [&str; 5] = ["PG", "DB", "DATABASE", "SQL", "MONGO"];

pub(super) fn act(call: Call<'_>, settings: &Settings) -> Option<Act> {
    let inside = runs_inside(call);
    let words = inside.map(|words| begin(words).words);
    let within = words.and_then(<[String]>::split_first);
    let within = within.map(|(program, all)| Call {
        program: called(program),
        all,
    });
    let does = within.unwrap_or(call);
    let migrates = migrates(does)?;
    let is_forced = does.program == "php" && does.has(&["--force"]);
    let is_elsewhere = is_forced
        || is_far(call, settings)
        || is_said_to_be_elsewhere(call)
        || settings.iter().any(|(name, value)| {
            is_live(value)
                || is_an_address_elsewhere(value)
                || names_a_host_of_data(name) && !value.contains('$') && !is_here(value)
        });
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
            ["db", "push", ..] => Some(Act::ChangeDatabase),
            _ => None,
        },
        "alembic" => changes(says(&["upgrade"]), says(&["downgrade"])),
        "rails" | "rake" => changes(says(&["db:migrate"]), says(&["db:drop", "db:reset"])),
        "manage.py" => changes(rest.first() == Some(&"migrate"), false),
        "php" => {
            let migrates = rest
                .get(1)
                .copied()
                .filter(|_| rest.first() == Some(&"artisan"));
            let does = migrates.and_then(|does| does.strip_prefix("migrate"));
            let goes_back = [":fresh", ":refresh", ":reset", ":rollback"];
            does.and_then(|does| changes(does.is_empty(), goes_back.contains(&does)))
        }
        "knex" => changes(
            says(&["migrate:latest", "migrate:up"]),
            says(&["migrate:rollback", "migrate:down"]),
        ),
        "sequelize" => changes(says(&["db:migrate"]), says(&["db:drop", "db:migrate:undo"])),
        "typeorm" => changes(
            says(&["migration:run"]),
            says(&["migration:revert", "schema:drop"]),
        ),
        "drizzle-kit" => changes(says(&["migrate", "push"]), says(&["drop"])),
        program if program.starts_with("python") => by_python(call),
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
            _ => (after && !is_a_flag).then_some(word),
        };
        value.is_some_and(is_live) || is_an_address_elsewhere(word)
    })
}

fn names_a_host_of_data(name: &str) -> bool {
    let name = name.to_uppercase();
    name.ends_with("HOST") && OF_A_DATABASE.iter().any(|of| name.contains(of))
}

pub(super) fn is_live(value: &str) -> bool {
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

pub(super) fn names_this_mac(address: &str) -> bool {
    let place = address.strip_prefix("tcp://").unwrap_or(address);
    let place = place.split('/').next().and_then(without_a_port);
    place.is_some_and(|host| HERE.contains(&host))
}

fn is_here(host: &str) -> bool {
    HERE.contains(&host)
        || HERE_AS.iter().any(|end| host.ends_with(end))
        || !host.contains(['.', ':'])
}
