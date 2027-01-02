use std::path::Path;

use ade_core::ProjectId;
use ade_project::Ground;
use gpui_kit::prelude::*;
use gpui_kit::{Div, Entity};

use crate::cockpit::Cockpit;
use crate::fault::{Notice, about_ground, about_scenarios};
use crate::ids;
use crate::page::Leaf;
use crate::tokens::space;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    pub is_gone: bool,
    pub said: String,
}

impl Unread {
    pub(super) fn of(folder: &Path, said: String) -> Self {
        Self {
            is_gone: !folder.is_dir(),
            said,
        }
    }
}

pub(super) fn unread(
    cockpit: &Entity<Cockpit>,
    (project, root): (ProjectId, &Path),
    why: &Unread,
    leaf: Leaf,
) -> Div {
    let fault = match why.is_gone {
        true => about_ground(&Ground::Gone, project, root),
        false => about_scenarios(),
    };
    let fault = fault.said(why.said.as_str());
    let notice = Notice::new(ids::SCENARIOS_PROBLEM, fault, cockpit).yields_when(true);
    leaf.row(notice).pt(space::S6)
}
