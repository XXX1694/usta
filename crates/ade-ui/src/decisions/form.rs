use std::path::PathBuf;
use std::sync::Arc;

use ade_core::time;
use ade_project::{DecisionStatus, NewDecision, keys_to_cut};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::{ActiveTheme, WindowExt as _, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Entity, TestSupportExt, Window, div};

use super::{DAY, Said, title_of};
use crate::choice::{Hang, Options, choice};
use crate::cockpit::{Cockpit, KeptDecision};
use crate::folio::{blank, labelled, lines, measure, parted};
use crate::ids;
use crate::page;
use crate::toasts::{self, Toast};
use crate::tokens::{Type, press, space};
use crate::words::Words as _;

const TEXT_LINES: usize = 10;
const WHY_LINES: usize = 4;

pub struct DecisionForm {
    cockpit: Entity<Cockpit>,
    said: Said,
    title: Entity<InputState>,
    what: Entity<TextareaState>,
    why: Entity<TextareaState>,
    before: Vec<Arc<KeptDecision>>,
    replaces: Option<usize>,
    note: Option<String>,
    is_saving: bool,
}

impl DecisionForm {
    pub fn new(
        cockpit: Entity<Cockpit>,
        said: Said,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let title = title_of(&said.text);
        let text = said.text.clone();
        let title = cx.new(|cx| InputState::new(window, cx).default_value(title));
        let what = cx.new(|cx| {
            let mut state = TextareaState::new(window, cx).auto_grow(3, TEXT_LINES);
            state.set_value(text, window, cx);
            state
        });
        let why = cx.new(|cx| TextareaState::new(window, cx).auto_grow(1, WHY_LINES));
        let before = cockpit
            .read(cx)
            .decisions_of(said.project)
            .filter(|kept| kept.decision.status == DecisionStatus::Accepted)
            .cloned()
            .collect();
        cx.observe(&what, |_, _, cx| cx.notify()).detach();
        cx.observe(&why, |_, _, cx| cx.notify()).detach();
        Self {
            cockpit,
            said,
            title,
            what,
            why,
            before,
            replaces: None,
            note: None,
            is_saving: false,
        }
    }

    pub fn title(&self) -> &Entity<InputState> {
        &self.title
    }

    pub fn replace(&mut self, before: Option<usize>, cx: &mut Context<Self>) {
        self.replaces = before.filter(|at| *at < self.before.len());
        cx.notify();
    }

    fn replaced_file(&self) -> Option<PathBuf> {
        let before = self.before.get(self.replaces?)?;
        let name = before.decision.file.file_name()?;
        let here = self.said.root.join(".ade/decisions").join(name);
        Some(match here.is_file() {
            true => here,
            false => before.decision.file.clone(),
        })
    }

    fn wanted(&self, cx: &App) -> NewDecision {
        NewDecision {
            title: self.title.read(cx).value().trim().to_owned(),
            what: self.what.read(cx).value().trim().to_owned(),
            why: self.why.read(cx).value().trim().to_owned(),
            date: time::now()
                .with_timezone(&chrono::Local)
                .format(DAY)
                .to_string(),
            made_in: Some(self.said.made_in.clone()),
            replaces: self.replaced_file(),
        }
    }

    pub fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_saving {
            return;
        }
        let new = self.wanted(cx);
        if new.title.is_empty() || new.what.is_empty() {
            self.note = Some(say::knowledge::needs_both().to_owned());
            cx.notify();
            return;
        }
        self.is_saving = true;
        let root = self.said.root.clone();
        let saving = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.decide(root, new, cx));
        cx.spawn_in(window, async move |this, cx| {
            let saved = saving.await;
            this.update_in(cx, |this, window, cx| {
                this.is_saving = false;
                match saved {
                    Ok(saved) => {
                        if saved.leaves_the_earlier {
                            let told = say::knowledge::replaced_with_the_merge();
                            toasts::push(Toast::info(told), window, cx);
                        }
                        window.close_dialog(cx);
                    }
                    Err(problem) => this.note = Some(problem),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    pub(super) fn answers(&self, cx: &Context<Self>) -> Div {
        let save = Button::new(ids::DECISION_SAVE)
            .label(say::common::save())
            .commit(self.is_saving, cx)
            .on_click(cx.listener(|form, _, window, cx| form.save(window, cx)));
        let cancel = Button::new(ids::DECISION_CANCEL)
            .label(say::common::cancel())
            .word(cx.theme().foreground, cx)
            .mr(-press::PAD)
            .on_click(|_, window, cx| window.close_dialog(cx));
        div()
            .w_full()
            .pl(measure::LABEL + measure::LABEL_GAP)
            .pt(space::S1)
            .child(parted(save, Some(cancel.into_any_element())))
    }

    fn named(&self, at: Option<usize>) -> String {
        let before = at.and_then(|at| self.before.get(at));
        before.map_or_else(
            || say::knowledge::replaces_nothing().to_owned(),
            |before| before.decision.title.clone(),
        )
    }
}

impl Render for DecisionForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut offered = vec![None];
        offered.extend((0..self.before.len()).map(Some));
        let form = cx.weak_entity();
        let replaces = (!self.before.is_empty()).then(|| {
            let options = Options::named(self.replaces, &offered, |at| self.named(at));
            labelled(
                say::knowledge::replaces(),
                choice(
                    ids::DECISION_REPLACES,
                    Hang::Start,
                    options,
                    move |at, cx| {
                        form.update(cx, |form, cx| form.replace(at, cx)).ok();
                    },
                    cx,
                ),
                cx,
            )
        });
        let told = [
            Some(say::knowledge::a_file_you_commit()),
            self.said
                .is_in_a_copy
                .then(say::knowledge::comes_with_the_merge),
        ];
        let told = told.into_iter().flatten().collect::<Vec<_>>().join(" ");
        let cut = keys_to_cut(&self.wanted(cx));
        let cut = (cut > 0).then(|| page::hint(say::knowledge::keys_will_be_cut(cut), cx));
        let danger = cx.theme().danger;
        let note = self.note.clone().map(|note| {
            div()
                .id(ids::DECISION_NOTE)
                .type_meta()
                .text_color(danger)
                .child(note)
                .test_support()
        });
        let under = v_flex()
            .pl(measure::LABEL + measure::LABEL_GAP)
            .gap(space::S2)
            .child(page::hint(told, cx))
            .children(cut)
            .children(note);
        v_flex()
            .w_full()
            .gap(space::S4)
            .child(labelled(
                say::knowledge::decision(),
                blank(ids::DECISION_TITLE, &self.title).named(say::knowledge::decision()),
                cx,
            ))
            .child(labelled(
                say::knowledge::what_is_decided(),
                lines(
                    ids::DECISION_WHAT,
                    &self.what,
                    say::knowledge::what_is_decided(),
                ),
                cx,
            ))
            .child(labelled(
                say::knowledge::why_is_it_so(),
                lines(ids::DECISION_WHY, &self.why, say::knowledge::why_is_it_so()),
                cx,
            ))
            .children(replaces)
            .child(under)
    }
}
