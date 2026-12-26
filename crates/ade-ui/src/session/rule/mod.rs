mod card;
mod form;
mod sight;
mod sign;

use std::collections::HashSet;

use ade_core::{EventId, RowKind, TimelineItem};
use gpui_kit::base::TextSelection;
use gpui_kit::{App, Context, FocusHandle, Window};

pub(super) use self::card::{offered, under};
use self::form::Form;
pub(super) use self::sign::sign;
use super::SessionView;
use super::decided::piece_of;
use super::items::body_of;
use crate::cockpit::{RuleCard, RuleFile, RuleStands};

const OF_ITS_CARD: &str = "rule-";

pub(super) struct Rules {
    pub(super) sign: FocusHandle,
    form: Option<Form>,
    shown: HashSet<EventId>,
}

impl Rules {
    pub(super) fn new(cx: &App) -> Self {
        Self {
            sign: cx.focus_handle().tab_stop(true),
            form: None,
            shown: HashSet::new(),
        }
    }

    fn form_of(&self, key: EventId) -> Option<&Form> {
        let form = self.form.as_ref()?;
        (form.key == key && form.is_open).then_some(form)
    }

    fn draft_of(&mut self, key: EventId) -> Option<&mut Form> {
        self.form.as_mut().filter(|form| form.key == key)
    }
}

impl SessionView {
    fn fold_of_a_rule(&self, key: EventId) -> EventId {
        let session = self.shown.unwrap_or_default();
        EventId::derived(session, &format!("{OF_ITS_CARD}{key}"))
    }

    pub(super) fn hears_an_offer(&self, item: &TimelineItem, cx: &mut Context<Self>) {
        let TimelineItem::Row(row) = item else {
            return;
        };
        if row.kind() != RowKind::Rule || self.cockpit.read(cx).rule_card(row.key()).is_some() {
            return;
        }
        if let Some(event) = row.events().first().cloned() {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.hears_an_offer(&event, cx));
        }
    }

    pub(super) fn is_a_quiet_offer(&self, item: &TimelineItem, cx: &App) -> bool {
        let TimelineItem::Row(row) = item else {
            return false;
        };
        let key = row.key();
        let is_moving = self.folds.moves(self.fold_of_a_rule(key), cx);
        let card = self.cockpit.read(cx).rule_card(key);
        let is_shown = card.is_some_and(RuleCard::is_shown);
        row.kind() == RowKind::Rule && !is_shown && !is_moving
    }

    pub(super) fn the_rule_changed(&mut self, key: EventId, cx: &mut Context<Self>) {
        let state = self.cockpit.read(cx).state();
        let timeline = self.shown.and_then(|shown| state.timeline(shown));
        let Some(row) = timeline.and_then(|timeline| timeline.row_of(key)) else {
            return;
        };
        let card = self.cockpit.read(cx).rule_card(key);
        let is_shown = card.is_some_and(RuleCard::is_shown);
        let is_written = card.is_some_and(|card| matches!(card.stands, RuleStands::Kept(_)));
        let was_shown = match is_shown {
            true => !self.rules.shown.insert(key),
            false => self.rules.shown.remove(&key),
        };
        if was_shown != is_shown {
            self.folds.turn(self.fold_of_a_rule(key), is_shown, cx);
        }
        if (!is_shown || is_written) && self.rules.draft_of(key).is_some() {
            self.rules.form = None;
        }
        self.list.remeasure_items(row..row + 1);
        cx.notify();
    }

    pub fn makes_a_rule(
        &mut self,
        message: EventId,
        selected: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let card = self.cockpit.read(cx).rule_card(message);
        if card.is_some_and(RuleCard::is_shown) {
            return self
                .cockpit
                .update(cx, |cockpit, cx| cockpit.closes_the_rule(message, cx));
        }
        let state = self.cockpit.read(cx).state();
        let said = self.shown.and_then(|session| {
            let whole = body_of(state.timeline(session)?.event(message)?);
            Some((session, piece_of(whole, selected).to_owned()))
        });
        let begun = said.is_some_and(|(session, words)| {
            self.cockpit.update(cx, |cockpit, cx| {
                cockpit.begins_a_rule(session, message, &words, cx)
            })
        });
        if begun {
            self.edits_the_rule(message, window, cx);
        }
    }

    fn makes_a_rule_of_the_selected(
        &mut self,
        message: EventId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let selected = TextSelection::selected_text(window, cx);
        self.makes_a_rule(message, &selected, window, cx);
    }

    pub(super) fn edits_the_rule(
        &mut self,
        key: EventId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(draft) = self.rules.draft_of(key) {
            draft.opens_again(window, cx);
            return self.the_rule_changed(key, cx);
        }
        let card = self.cockpit.read(cx).rule_card(key);
        let Some(rule) = card.map(|card| card.rule.clone()) else {
            return;
        };
        self.rules.form = Some(Form::new(key, &rule, window, cx));
        self.the_rule_changed(key, cx);
    }

    fn finds_fault(&mut self, key: EventId, fault: Option<String>, cx: &mut Context<Self>) {
        let Some(form) = self.rules.draft_of(key) else {
            return;
        };
        form.is_sought = true;
        if form.fault != fault {
            form.fault = fault;
            self.the_rule_changed(key, cx);
        }
        cx.notify();
    }

    pub fn saves_the_rule(&mut self, key: EventId, cx: &mut Context<Self>) {
        let written = self.rules.form_of(key).map(|form| form.rule(cx));
        let card = self.cockpit.read(cx).rule_card(key);
        let known = card.map(|card| card.rule.clone());
        match written.or(known.map(Ok)) {
            Some(Ok(rule)) => {
                self.finds_fault(key, None, cx);
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.saves_a_rule(key, rule, cx));
            }
            Some(Err(fault)) => self.finds_fault(key, Some(fault), cx),
            None => {}
        }
    }

    fn leaves_the_form(&mut self, key: EventId, window: &mut Window, cx: &mut Context<Self>) {
        let card = self.cockpit.read(cx).rule_card(key);
        if !card.is_some_and(|card| card.is_offered) {
            return self.says_no_to_the_rule(key, window, cx);
        }
        if let Some(form) = self.rules.draft_of(key) {
            form.is_open = false;
        }
        self.the_rule_changed(key, cx);
        self.focus_composer(window, cx);
    }

    fn says_no_to_the_rule(&mut self, key: EventId, window: &mut Window, cx: &mut Context<Self>) {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.refuses_the_rule(key, cx));
        self.focus_composer(window, cx);
    }

    fn opens_the_file_of_a_rule(&mut self, key: EventId, file: RuleFile, cx: &mut Context<Self>) {
        let card = self.cockpit.read(cx).rule_card(key);
        if let Some(project) = card.map(|card| card.project) {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.shows_a_rule(project, file, cx));
        }
    }
}
