use chrono::{DateTime, TimeDelta, Utc};

use super::beat::{Role, project_id};
use super::{invoices, offline, others, rested, sign_in, splits};
use crate::bus::BusEvent;
use crate::demo::script::ProjectSpec;
use crate::demo::{atlas, harbor, ledger, pulse};
use crate::project::{Project, Surface};

const TIDE: ProjectSpec = ProjectSpec {
    name: "tide-cli",
    stack: "Rust",
    surfaces: &[Surface::Runtime],
    max_slots: 1,
    tracks: &[],
    past: None,
};

pub(super) const HARBOR: usize = 0;
pub(super) const ATLAS: usize = 1;
pub(super) const LEDGER: usize = 2;
pub(super) const PULSE: usize = 3;
pub(super) const TIDE_CLI: usize = 4;

pub(super) const PROJECTS: [(&ProjectSpec, i64); 5] = [
    (&harbor::PROJECT, 61),
    (&atlas::PROJECT, 44),
    (&ledger::PROJECT, 38),
    (&pulse::PROJECT, 29),
    (&TIDE, 12),
];

const COMPANY: [&Role; 10] = [
    &splits::ROLE,
    &sign_in::ASKING,
    &invoices::ROLE,
    &others::PAYMENTS,
    &others::TRANSFERS,
    &others::RATE_LIMITS,
    &others::CURRENCY,
    &others::WIDGET,
    &others::RINGS,
    &others::COMPLETIONS,
];

pub(super) fn company(star: &'static Role) -> Vec<&'static Role> {
    let mut company = COMPANY.to_vec();
    if let Some(known) = company.iter_mut().find(|known| known.key == star.key) {
        *known = star;
        return company;
    }
    let stands_in = star.key == offline::KEY;
    match company
        .iter()
        .position(|known| stands_in && known.key == sign_in::KEY)
    {
        Some(at) => company[at] = star,
        None => company.insert(0, star),
    }
    company
}

pub(super) fn who_rested(star: &'static Role) -> Vec<&'static Role> {
    let mut company = company(star);
    for rested in [&rested::READY, &rested::RED_AT_THE_END] {
        if let Some(known) = company.iter_mut().find(|known| known.key == rested.key) {
            *known = rested;
        }
    }
    company
}

pub(super) fn projects(now: DateTime<Utc>) -> Vec<BusEvent> {
    (0u32..)
        .zip(PROJECTS)
        .map(|(index, (spec, days))| {
            let added = now - TimeDelta::days(days);
            let project = Project::new(spec.name, format!("~/demo/{}", spec.name))
                .with_id(project_id(index))
                .with_stack(spec.stack)
                .with_surfaces(spec.surfaces.iter().copied())
                .with_max_slots(spec.max_slots)
                .with_position(index)
                .with_timestamps(added, added);
            BusEvent::Project(project.into())
        })
        .collect()
}

pub(super) fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

pub(super) fn sentence(text: &str) -> String {
    format!("{}.", capitalized(text))
}
