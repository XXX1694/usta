use ade_core::SessionId;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, SharedString, TestSupportExt, Window};

use super::footer::quiet;
use super::next::{Foot, Next};
use super::steps::Steps;
use super::takes::what_goes_in;
use crate::cockpit::{GitAction, ToSave, unsaved_told};
use crate::editor::page::saving::saves_these;
use crate::forge::PrStep;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::{press, space};
use crate::words::Words as _;

fn sends_or_merges(next: Option<Next>) -> bool {
    matches!(
        next,
        Some(Next::Push | Next::OpenPr | Next::Merge | Next::Pr(PrStep::Merge { .. }))
    )
}

impl Panel {
    pub(super) fn has_unsaved(&self, session: SessionId, cx: &App) -> bool {
        !self.cockpit.read(cx).unsaved_in(session).is_empty()
    }

    pub(super) fn saves_first(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, Option<ToSave>, &mut Context<Self>) + 'static,
    ) {
        let Some(to_save) = self.cockpit.read(cx).to_save_in(session) else {
            return then(self, None, cx);
        };
        let saved = saves_these(to_save.files.clone(), window, cx);
        cx.spawn(async move |panel, cx| {
            if saved.await {
                panel
                    .update(cx, |panel, cx| then(panel, Some(to_save), cx))
                    .ok();
            }
        })
        .detach();
    }

    pub(super) fn finish_the_merge(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.saves_first(session, window, cx, move |panel, saved, cx| {
            panel.cockpit.update(cx, |cockpit, cx| {
                cockpit.git_act_on_saved(session, GitAction::FinishTheMerge, saved, cx);
            });
        });
    }
}

impl Steps<'_> {
    pub(super) fn hint_of_the_commit(&self, (rests, is_named): (bool, bool), cx: &App) -> String {
        let what = what_goes_in(self.view, is_named);
        let hint = match rests {
            true => what,
            false => say::panel::stays_on_this_mac(what),
        };
        let files = self.panel.cockpit.read(cx).unsaved_in(self.session.id);
        match unsaved_told(&files) {
            Some(told) => format!("{told} · {hint}"),
            None => hint,
        }
    }
}

pub(super) fn not_saved(
    panel: &Panel,
    session: SessionId,
    cx: &Context<Panel>,
) -> Option<(SharedString, Button)> {
    let told = unsaved_told(&panel.cockpit.read(cx).unsaved_in(session))?;
    let saves = Button::new(ids::CHANGES_SAVE)
        .label(say::code::save())
        .word(cx.theme().foreground, cx)
        .flex_none()
        .mr(-press::PAD)
        .on_click(cx.listener(move |panel, _, window, cx| {
            panel.saves_first(session, window, cx, |_, _, _| {});
        }));
    Some((told.into(), saves))
}

pub(super) fn before_it_goes(
    panel: &Panel,
    session: SessionId,
    foot: &Foot,
    cx: &Context<Panel>,
) -> Option<impl IntoElement + use<>> {
    let (told, saves) = not_saved(panel, session, cx).filter(|_| sends_or_merges(foot.next))?;
    let words = quiet(told.clone(), cx).flex_1().min_w_0().truncate();
    let row = h_flex()
        .id(ids::CHANGES_UNSAVED)
        .aria_label(told)
        .w_full()
        .pt(space::S2)
        .gap(space::S3)
        .child(words)
        .child(saves);
    Some(row.test_support())
}
