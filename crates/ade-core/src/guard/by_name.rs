use super::foreign::{LOOKS, OURS, server_and_name, words_of};
use super::{Guard, Kind};
use crate::asked::revealed;
use crate::deeds;
use crate::wish::Act;

const CANNOT_BE_UNDONE: [&str; 6] = ["merge", "delete", "destroy", "purge", "deploy", "publish"];
const MIGRATIONS: [&str; 2] = ["migration", "migrations"];
const APPLIES: [&str; 4] = ["apply", "execute", "push", "run"];
const REQUESTS: [&str; 4] = ["pull", "pr", "mr", "request"];

pub fn by_name(tool: &str) -> Option<Guard> {
    let (_, name) = server_and_name(tool).filter(|(server, _)| *server != OURS)?;
    let words = words_of(name);
    let place = |known: &[&str]| words.iter().position(|word| known.contains(&word.as_str()));
    if place(&MIGRATIONS).is_some() && place(&APPLIES).is_some() {
        let kind = Kind::Server;
        let act = Act::ChangeDatabase;
        return Some(Guard { kind, act });
    }
    let does = place(&CANNOT_BE_UNDONE)?;
    if place(&LOOKS).is_some_and(|looks| looks < does) {
        return None;
    }
    let act = match words.get(does).map(String::as_str) {
        Some("merge") if place(&REQUESTS).is_some() => Act::MergePullRequest,
        Some("deploy") => Act::DeployLive,
        _ => Act::UseTool(revealed(&deeds::label(tool)).into_owned()),
    };
    let kind = Kind::Final;
    Some(Guard { kind, act })
}
