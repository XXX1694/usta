use ade_core::veil::scrubbed;

use super::known::Known;
use super::{McpServer, Standing, Transport};

const BEFORE_THE_STATE: &str = " - ";
const BEFORE_THE_DETAIL: &str = " — ";
const AFTER_THE_NAME: &str = ": ";
const TARGETS: [&str; 3] = [": http", ": /", ": ${"];
const WAYS: [(&str, Transport); 4] = [
    (" (HTTP)", Transport::Http),
    (" (SSE)", Transport::Sse),
    (" (WS)", Transport::WebSocket),
    (" (stdio)", Transport::Stdio),
];
const BY_THE_ADDRESS: [(&str, Transport); 4] = [
    ("https://", Transport::Http),
    ("http://", Transport::Http),
    ("wss://", Transport::WebSocket),
    ("ws://", Transport::WebSocket),
];
const OPTION: &str = "--";
const HIDDEN: char = '…';

const STATES: [(&str, Standing); 10] = [
    ("connected", Standing::Connected),
    ("needs authentication", Standing::NeedsSignIn),
    ("failed to connect", Standing::DoesNotAnswer),
    ("connection error", Standing::DoesNotAnswer),
    ("connection timeout", Standing::DoesNotAnswer),
    ("pending approval", Standing::WaitsForApproval),
    ("not checked", Standing::IsNotTrusted),
    ("disabled", Standing::IsOff),
    ("blocked by enterprise", Standing::IsBlocked),
    ("not configured", Standing::HasNoAddress),
];

fn standing(said: &str) -> Option<Standing> {
    let said = said.trim_start_matches(|letter: char| !letter.is_alphanumeric());
    let said = said.to_lowercase();
    let known = STATES.iter().find(|(words, _)| {
        let rest = said.strip_prefix(words);
        rest.is_some_and(|rest| !rest.starts_with(char::is_alphanumeric))
    });
    known.map(|(_, standing)| *standing)
}

fn split(line: &str) -> Option<(&str, &str, Standing)> {
    let mut upto = line.len();
    while let Some(at) = line[..upto].rfind(BEFORE_THE_STATE) {
        let said = &line[at + BEFORE_THE_STATE.len()..];
        if let Some(standing) = standing(said) {
            let before = line[..at].trim_end();
            return Some((before.strip_suffix(" -").unwrap_or(before), said, standing));
        }
        upto = at + BEFORE_THE_STATE.len() - 1;
    }
    None
}

fn named<'a>(head: &'a str, names: &[String]) -> (&'a str, &'a str) {
    let of_the_project = names.iter().filter_map(|name| {
        let target = head.strip_prefix(name.as_str())?;
        let target = target.strip_prefix(AFTER_THE_NAME)?;
        Some((&head[..name.len()], target))
    });
    if let Some(known) = of_the_project.max_by_key(|(name, _)| name.len()) {
        return known;
    }
    let by_the_target = TARGETS.iter().filter_map(|sign| head.find(sign)).min();
    match by_the_target.or_else(|| head.find(AFTER_THE_NAME)) {
        Some(at) => (&head[..at], &head[at + AFTER_THE_NAME.len()..]),
        None => (head.strip_suffix(':').unwrap_or(head), ""),
    }
}

fn host(address: &str) -> Option<&str> {
    let (_, rest) = address.split_once("://")?;
    let host = rest.split(['/', '?', '#']).next()?;
    host.rsplit('@').next()
}

fn place(target: &str) -> String {
    let target = target.trim();
    if let Some(host) = host(target) {
        return host.to_owned();
    }
    let program = target.split_whitespace().next().unwrap_or_default();
    let name = program.rsplit('/').next().unwrap_or(program);
    match name.contains(['$', '=']) {
        true => HIDDEN.to_string(),
        false => name.to_owned(),
    }
}

pub(super) fn without_addresses(line: &str) -> String {
    let words = line.split(' ').map(|word| match host(word) {
        Some(host) => host.to_owned(),
        None => word.to_owned(),
    });
    let words = words.take_while(|word| !word.starts_with(OPTION));
    words.collect::<Vec<_>>().join(" ")
}

pub(super) fn read(line: &str, names: &[String]) -> Result<McpServer, String> {
    let Some((head, said, standing)) = split(line) else {
        return Err(as_it_came(line, names));
    };
    let marked = WAYS.iter().find(|(way, _)| head.ends_with(way));
    let head = marked.map_or(head, |(way, _)| &head[..head.len() - way.len()]);
    let (name, target) = named(head, names);
    let detail = said.split_once(BEFORE_THE_DETAIL).map(|(_, detail)| detail);
    let detail = detail.map(|detail| without_addresses(&scrubbed(detail.trim())));
    let known = Known::at(target);
    Ok(McpServer {
        name: scrubbed(name.trim()),
        place: match known {
            Some(known) => known.place(target).unwrap_or_else(|| place(target)),
            None => place(target),
        },
        known,
        standing,
        transport: marked.map(|(_, transport)| *transport).or(by_the(target)),
        detail: detail.filter(|detail| !detail.is_empty()),
    })
}

fn by_the(target: &str) -> Option<Transport> {
    let target = target.trim();
    let by_the_address = BY_THE_ADDRESS.iter().find(|(begins, _)| {
        let begun = target.get(..begins.len());
        begun.is_some_and(|begun| begun.eq_ignore_ascii_case(begins))
    });
    match by_the_address {
        Some((_, transport)) => Some(*transport),
        None => (!target.is_empty()).then_some(Transport::Stdio),
    }
}

fn as_it_came(line: &str, names: &[String]) -> String {
    let (head, state) = match line.rfind(BEFORE_THE_STATE) {
        Some(at) => (&line[..at], Some(&line[at + BEFORE_THE_STATE.len()..])),
        None => (line, None),
    };
    let (name, target) = named(head, names);
    let name = without_addresses(&scrubbed(name.trim()));
    let target = Some(place(target)).filter(|place| !place.is_empty());
    let head = match target {
        Some(target) => format!("{name}: {target}"),
        None => name,
    };
    match state {
        Some(state) => format!("{head} - {}", without_addresses(&scrubbed(state.trim()))),
        None => head,
    }
}
