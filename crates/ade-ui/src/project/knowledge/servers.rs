use ade_core::{Lack, ProjectId};
use ade_project::knowledge::{Owner, Price, about};
use ade_services::ToolWeights;
use ade_words as say;
use ade_words::figures::grouped;
use chrono::Local;

use super::line::{Act, Fold, Line, Section};
use super::lines::{Unfolded, of_a_source};
use crate::cockpit::Looked;
use crate::connections::{Connections, Weighed, warning_of, weight_of_usta};

#[derive(Clone, Debug, Default)]
pub struct Weighing {
    pub weighed: Option<Weighed>,
    pub is_weighing: bool,
    pub can_weigh: bool,
}

impl Weighing {
    pub fn of(connections: &Connections, project: ProjectId) -> Self {
        Self {
            weighed: connections.weights().of(project).cloned(),
            is_weighing: connections.weights().is_weighing(project),
            can_weigh: connections.can_look_around(),
        }
    }

    fn told(&self) -> Option<&ToolWeights> {
        self.weighed.as_ref()?.told.as_deref().ok()
    }
}

fn weight(tokens: usize) -> String {
    say::knowledge::about(grouped(about(tokens)))
}

fn long(id: &str, said: impl Into<String>) -> Line {
    Line {
        is_inside: true,
        is_long: true,
        ..Line::new(id, Section::AtStart, said, Act::Nothing)
    }
}

pub(super) fn servers(looked: &Looked, unfolded: &Unfolded) -> Vec<Line> {
    let counted = unfolded.weighing.told();
    let counted = counted.map_or(&[][..], |told| &told.servers);
    let prices = looked.known.prices(counted, weight_of_usta());
    if prices.servers.is_empty() {
        return Vec::new();
    }
    let (fold, section) = (Fold::Servers, Section::AtStart);
    let is_open = unfolded.folds.contains(&fold);
    let unknown = prices.without_data();
    let unknown = (unknown > 0).then(|| say::knowledge::servers_without_data(unknown));
    let part = say::knowledge::part_of_claude_code().to_owned();
    let note = std::iter::once(part).chain(unknown).collect::<Vec<_>>();
    let mut told = vec![Line {
        is_open: Some(is_open),
        label: Some(grouped(prices.servers.len())),
        right: prices.whole().map(weight),
        note: Some(note.join(" · ")),
        ..Line::new(fold.id(), section, fold.title(), Act::Fold(fold))
    }];
    if is_open {
        let rows = prices.servers.iter().enumerate();
        told.extend(rows.map(|(at, price)| row(looked, at, price)));
        told.extend(about_requests(unfolded.weighing));
        told.extend(ways(looked, unfolded.weighing));
    }
    told
}

fn row(looked: &Looked, at: usize, price: &Price) -> Line {
    let section = Section::AtStart;
    let line = match price.source {
        Some(source) => of_a_source(looked, source, section),
        None => Line::new("", section, price.name, Act::Nothing),
    };
    let known = price.tokens.map(weight);
    let unknown = || say::knowledge::no_data().to_owned();
    let is_ours = price
        .source
        .is_some_and(|source| source.owner == Owner::Usta);
    let warning = warning_of(price.name).filter(|_| !is_ours);
    let notes = [line.note.as_deref(), warning].into_iter().flatten();
    let notes = notes.collect::<Vec<_>>().join(" · ");
    Line {
        id: format!("{}-{at}-{}", Fold::Servers.id(), price.name),
        is_inside: true,
        right: price.is_on().then(|| known.unwrap_or_else(unknown)),
        note: Some(notes).filter(|notes| !notes.is_empty()),
        ..line
    }
}

fn about_requests(weighing: &Weighing) -> Vec<Line> {
    let (now, later) = weighing.told().map_or((None, None), |told| {
        (told.in_every_request, told.when_needed)
    });
    let now = now.map(|now| say::knowledge::tools_in_every_request(grouped(about(now))));
    let later = later.map(|later| say::knowledge::tools_when_needed(grouped(about(later))));
    let known = [("servers-now", now), ("servers-later", later)];
    let known: Vec<Line> = known
        .into_iter()
        .filter_map(|(id, said)| Some(long(id, said?)))
        .collect();
    match known.is_empty() {
        true => vec![long(
            "servers-share",
            say::knowledge::tools_share_is_not_known(),
        )],
        false => known,
    }
}

fn trouble(lack: &Lack) -> &'static str {
    match lack {
        Lack::NoProgram => say::connections::claude_is_not_here(),
        Lack::TimedOut => say::connections::took_too_long(),
        Lack::Offline => say::connections::no_network(),
        _ => say::knowledge::could_not_count(),
    }
}

fn ways(looked: &Looked, weighing: &Weighing) -> Vec<Line> {
    let mut told = Vec::new();
    if let Some(weighed) = &weighing.weighed {
        told.push(match &weighed.told {
            Ok(_) => {
                let clock = weighed.at.with_timezone(&Local).format("%H:%M");
                long("servers-counted", say::knowledge::counted_at(clock))
            }
            Err(lack) => long("servers-trouble", trouble(lack)),
        });
    }
    if !weighing.can_weigh {
        return told;
    }
    if !looked.known.is_trusted {
        told.push(long("servers-trust", say::knowledge::trust_to_count()));
        return told;
    }
    if weighing.is_weighing {
        told.push(long("servers-counting", say::knowledge::counting_tokens()));
        return told;
    }
    let again = weighing.weighed.is_some();
    if !again {
        told.push(long(
            "servers-starts",
            say::knowledge::counting_starts_servers(),
        ));
    }
    let word = match again {
        true => say::knowledge::count_tokens_again(),
        false => say::knowledge::count_tokens(),
    };
    told.push(Line {
        is_inside: true,
        is_a_word: true,
        ..Line::new("servers-count", Section::AtStart, word, Act::Weigh)
    });
    told
}
