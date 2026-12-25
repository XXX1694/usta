use ade_core::AgentKind;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, FontWeight, SharedString, Stateful, TestSupportExt, Window, div,
    relative,
};

use super::SessionView;
use super::slash::{self, Pick};
use crate::fill;
use crate::ids;
use crate::tokens::{Type, radius, size, space};
use crate::widgets::row_icon;

impl SessionView {
    pub(super) fn slash_picks(&self, cx: &Context<Self>) -> Vec<Pick> {
        let shown = self
            .shown
            .and_then(|id| self.cockpit.read(cx).state().session(id));
        if shown.is_some_and(|session| session.agent == AgentKind::Acp) {
            return Vec::new();
        }
        let written = self.composer.read(cx).value();
        let Some(query) = slash::slash_query(&written) else {
            return Vec::new();
        };
        if self.slash.closed.as_deref() == Some(query) {
            return Vec::new();
        }
        slash::picks(query)
    }

    pub(super) fn slash_open(&self, cx: &Context<Self>) -> bool {
        !self.slash_picks(cx).is_empty()
    }

    pub(super) fn slash_move(&mut self, step: isize, cx: &mut Context<Self>) {
        let count = self.slash_picks(cx).len();
        if count == 0 {
            return;
        }
        let at = self.slash.pick.min(count - 1) as isize;
        self.slash.pick = (at + step).rem_euclid(count as isize) as usize;
        self.slash.chosen = true;
        cx.notify();
    }

    pub(super) fn slash_enter_takes(&self, cx: &Context<Self>) -> bool {
        let written = self.composer.read(cx).value();
        self.slash_open(cx)
            && (self.slash.chosen || slash::slash_query(&written).is_some_and(slash::named))
    }

    pub(super) fn slash_close(&mut self, cx: &mut Context<Self>) {
        self.slash.closed = Some(self.composer.read(cx).value().to_string());
        cx.notify();
    }

    pub(super) fn slash_accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let picks = self.slash_picks(cx);
        if let Some(pick) = picks.get(self.slash.pick.min(picks.len().saturating_sub(1))) {
            self.take_pick(*pick, window, cx);
        }
    }

    pub(super) fn take_pick(&mut self, pick: Pick, window: &mut Window, cx: &mut Context<Self>) {
        if !self.picked(pick, window, cx) {
            return;
        }
        self.slash.restart();
        self.slash.closed = None;
        self.composer
            .update(cx, |composer, cx| composer.set_value("", window, cx));
        cx.notify();
    }

    fn picked(&mut self, pick: Pick, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let ready = self.cockpit.read(cx).can_send(cx);
        match pick {
            Pick::Goal => self.enter_goal_mode(window, cx),
            Pick::Beside => self.opens_the_side_sheet(window, cx),
            Pick::Run(command) => return self.run_command(command.text, cx),
            Pick::Effort if ready => self.open_effort(window, cx),
            Pick::Clear if ready => self.confirm_clear(window, cx),
            Pick::Effort | Pick::Clear => return false,
        }
        true
    }
}

pub(super) fn list(view: &SessionView, cx: &Context<SessionView>) -> Option<AnyElement> {
    let picks = view.slash_picks(cx);
    if picks.is_empty() {
        return None;
    }
    let chosen = view.slash.pick.min(picks.len() - 1);
    let several = picks.len() > 1;
    let rows = picks.iter().enumerate().map(|(index, pick)| {
        let pick = *pick;
        row(pick, index == chosen, several, cx)
            .on_click(cx.listener(move |view, _, window, cx| view.take_pick(pick, window, cx)))
            .test_support()
    });
    Some(
        panel(rows, cx)
            .id(ids::SLASH_LIST)
            .occlude()
            .absolute()
            .left_0()
            .right_0()
            .bottom(relative(1.))
            .mb(space::S2)
            .test_support()
            .into_any_element(),
    )
}

pub fn panel(rows: impl IntoIterator<Item = impl IntoElement>, cx: &App) -> Div {
    let theme = cx.theme();
    v_flex()
        .p(space::S1)
        .gap(space::S0_5)
        .rounded(radius::LG)
        .border_1()
        .border_color(theme.border)
        .bg(theme.popover)
        .children(rows)
}

pub fn row(pick: Pick, chosen: bool, divided: bool, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let command = pick.command();
    let danger = pick == Pick::Clear;
    let tint = if danger {
        theme.danger
    } else {
        theme.muted_foreground
    };
    h_flex()
        .id(ids::slash_row(command.text))
        .w_full()
        .h(size::ROW_LG)
        .px(space::S3)
        .gap(space::S2)
        .rounded(radius::MD)
        .when(chosen, |row| row.bg(fill::menu_row(cx)))
        .hover(|row| row.bg(fill::menu_row(cx)))
        .when(danger && divided, |row| {
            row.mt(space::S1).border_t_1().border_color(theme.border)
        })
        .child(row_icon(command.icon).text_color(tint))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_body()
                .font_weight(FontWeight::MEDIUM)
                .when(danger, |label| label.text_color(theme.danger))
                .child(SharedString::from(command.label())),
        )
        .child(
            div()
                .flex_none()
                .type_meta()
                .font_family(theme.mono_font_family.clone())
                .text_color(theme.muted_foreground)
                .child(SharedString::from(command.text)),
        )
}
