use ade_core::forge::Repo;
use gpui_kit::component::button::Button;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, FontWeight, SharedString, TestSupportExt, Window};

use super::footer::quiet;
use super::next::Needs;
use super::steps::Steps;
use crate::forge::WayIn;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::space;
use crate::widgets::mono;
use crate::words::Words as _;

impl Steps<'_> {
    pub(super) fn enter(&self, way: WayIn, cx: &Context<Panel>) -> Button {
        let button = Button::new(ids::CHANGES_ENTER);
        let Some(repo) = self.view.repo.clone() else {
            return button;
        };
        let leads = self.panel.leads_with_a_step(cx);
        button
            .label(way.label(repo.kind))
            .first(leads, self.busy, cx)
            .font_weight(FontWeight::MEDIUM)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.goes_in(way, repo.clone(), window, cx);
            }))
    }
}

impl Panel {
    pub(super) fn goes_in(
        &mut self,
        way: WayIn,
        repo: Repo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cockpit = self.cockpit.clone();
        window.defer(cx, move |window, cx| {
            way.mend(&repo).run(&cockpit, window, cx);
        });
    }
}

pub(super) fn needed(needs: &Needs, cx: &App) -> impl IntoElement + use<> {
    let told = SharedString::from(needs.told.clone());
    let command = needs.command.clone().map(SharedString::from);
    v_flex()
        .pt(space::S3)
        .gap(space::S1)
        .child(
            quiet(told.clone(), cx)
                .id(ids::CHANGES_PR_UNDER)
                .aria_label(told)
                .test_support(),
        )
        .children(command.map(|command| mono(command, cx)))
}
