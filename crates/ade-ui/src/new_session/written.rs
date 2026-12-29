use ade_core::ProjectId;
use gpui_kit::{App, Entity, Global, Window};

use super::open;
use crate::cockpit::{Cockpit, TakenIssue};

#[derive(Default)]
pub(super) struct Written {
    pub(super) words: String,
    pub(super) issue: Option<TakenIssue>,
}

impl Global for Written {}

pub fn open_with(
    cockpit: &Entity<Cockpit>,
    project: Option<ProjectId>,
    task: &str,
    window: &mut Window,
    cx: &mut App,
) {
    *cx.default_global::<Written>() = Written {
        words: task.to_owned(),
        issue: None,
    };
    open(cockpit, project, window, cx);
}

pub fn open_adding(
    cockpit: &Entity<Cockpit>,
    project: Option<ProjectId>,
    words: &str,
    window: &mut Window,
    cx: &mut App,
) {
    let kept = &mut cx.default_global::<Written>().words;
    let is_there = kept.contains(words);
    match kept.trim().is_empty() {
        true => words.clone_into(kept),
        false if is_there => {}
        false => *kept = format!("{}\n\n{words}", kept.trim_end()),
    }
    open(cockpit, project, window, cx);
}
