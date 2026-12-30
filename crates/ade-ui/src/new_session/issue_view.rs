use gpui_kit::prelude::*;
use gpui_kit::{Context, Div};

use super::NewSessionForm;
use super::found::{Found, Shown};
use crate::folio::labelled;
use crate::tokens::space;

impl NewSessionForm {
    pub(super) fn issue_row(&self, cx: &Context<Self>) -> Option<Div> {
        let sighted = self.issue.as_ref().filter(|_| self.takes_a_task())?;
        let below = match &sighted.found {
            Found::Here(taken) => {
                let shown = Shown {
                    number: taken.issue.number,
                    title: &taken.issue.title,
                    author: &taken.issue.author,
                    text: &taken.body.text,
                    is_open: taken.issue.is_open,
                    hid_something: taken.body.hid_something,
                    shows_whole: sighted.shows_whole,
                    branch: None,
                    asks: Shown::asks_first(&taken.issue.author),
                };
                let away = cx.listener(|form, _, window, cx| form.let_the_issue_go(window, cx));
                let turns = cx.listener(|form, _, _, cx| {
                    if let Some(sighted) = &mut form.issue {
                        sighted.shows_whole = !sighted.shows_whole;
                    }
                    cx.notify();
                });
                shown.block(away, turns, cx)
            }
            found => found.line(&sighted.id, &self.cockpit, cx)?,
        };
        Some(labelled("", below, cx).pb(space::S2))
    }
}
