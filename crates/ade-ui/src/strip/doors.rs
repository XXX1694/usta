use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt as _, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    Action, AnyElement, AnyView, App, Context, Div, ElementId, Role, SharedString, Stateful,
    TestSupportExt, Window, div,
};

use super::{Door, Strip};
use crate::cockpit::{CenterView, HomeKey};
use crate::figures::figures;
use crate::focus::Keyboard as _;
use crate::key_caps::key_caps;
use crate::look::ActiveLook as _;
use crate::shortcuts::{NewSession, NextNeedsYou, OpenPalette, TogglePanel, ToggleSidebar};
use crate::surface::{capsule, chrome_row};
use crate::theme::layout;
use crate::tokens::{Type, size, strip as measure};
use crate::widgets::{brand_mark, dot, inline_icon};
use crate::{bar, command_palette, fill, home, ids, new_session, release};

pub(super) fn door(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    chosen: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let theme = cx.theme();
    let (bright, quiet) = (theme.foreground, theme.muted_foreground);
    chrome_row(id, chosen, |_, _| (), window, cx)
        .flex_none()
        .h(measure::PILL)
        .px(measure::DOOR_PAD)
        .gap(measure::PILL_GAP)
        .rounded_full()
        .type_meta()
        .whitespace_nowrap()
        .text_color(if chosen { bright } else { quiet })
        .hover(move |door| door.text_color(bright))
        .role(Role::Button)
        .aria_label(name)
        .keyboard_stop(cx)
}

pub(super) fn square(door: Stateful<Div>) -> Stateful<Div> {
    door.w(measure::PILL).px_0().justify_center()
}

pub(super) fn frame(cx: &App) -> Div {
    capsule(cx)
        .h(size::ROW)
        .p(measure::INSIDE)
        .gap(measure::BETWEEN)
}

pub(super) fn divider(cx: &App) -> Div {
    div()
        .flex_none()
        .w(layout::HAIRLINE)
        .h(measure::DIVIDER)
        .bg(cx.look().glass.hair)
}

fn told_with(
    told: impl Into<SharedString>,
    action: impl Action + Clone,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let told = told.into();
    move |window, cx| words(&told).action(&action, None).build(window, cx)
}

pub(super) fn hinted(
    door: Stateful<Div>,
    is_open: bool,
    window: &mut Window,
    cx: &mut App,
    hint: impl Fn(&mut Window, &mut App) -> AnyView + 'static,
) -> Stateful<Div> {
    match is_open || window.has_active_dialog(cx) {
        true => door,
        false => door.tooltip(hint),
    }
}

fn named(told: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let told = told.into();
    move |window, cx| words(&told).build(window, cx)
}

fn words(told: &SharedString) -> Tooltip {
    let told = told.clone();
    Tooltip::element(move |_, _| div().child(told.clone()).test_text(told.clone()))
}

impl Strip {
    pub(super) fn places(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let view = self.cockpit.read(cx);
        let (at_home, lists) = (view.view() == CenterView::Home, view.projects_open());
        let newer = release::offered(&self.cockpit, cx).filter(|_| !bar::is_shown(view, cx));
        let newer = newer.zip(release::sign(size::ICON.px(), cx));
        let (homeward, lister) = (self.cockpit.clone(), self.cockpit.clone());
        let home = door(ids::STRIP_HOME, say::commands::home(), at_home, window, cx)
            .child(brand_mark(size::ICON.px(), cx));
        let home = hinted(home, at_home, window, cx, named(say::commands::home()))
            .on_click(move |_, _, cx| homeward.update(cx, |cockpit, cx| cockpit.show_home(cx)))
            .test_support()
            .track_focus(self.stop(Door::Home));
        let chevron = match lists {
            true => IconName::ChevronUp,
            false => IconName::ChevronDown,
        };
        let projects = say::commands::projects();
        let projects = door(ids::STRIP_PROJECTS, projects, lists, window, cx)
            .aria_expanded(lists)
            .child(projects)
            .child(inline_icon(chevron).text_color(fill::idle(cx)));
        let projects = hinted(
            projects,
            lists,
            window,
            cx,
            told_with(say::commands::projects(), ToggleSidebar),
        )
        .on_click(move |_, _, cx| lister.update(cx, |cockpit, cx| cockpit.toggle_projects(cx)))
        .test_support()
        .track_focus(self.stop(Door::Projects));
        let newer = newer.map(|(offer, sign)| {
            let (told, taker) = (offer.text.clone(), self.cockpit.clone());
            let newer = door(ids::STRIP_NEWER, offer.spoken.clone(), false, window, cx);
            let newer = square(newer).child(sign);
            hinted(newer, false, window, cx, named(told))
                .on_click(move |_, window, cx| release::takes(&taker, window, cx))
                .test_support()
                .track_focus(self.stop(Door::Newer))
        });
        frame(cx)
            .child(home)
            .children(newer)
            .child(divider(cx))
            .child(projects)
            .into_any_element()
    }

    pub(super) fn begins(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let launcher = self.cockpit.clone();
        let told = say::commands::new_session();
        let begin = door(ids::STRIP_NEW_SESSION, told, false, window, cx);
        let begin = square(begin).child(inline_icon(IconName::Plus));
        hinted(begin, false, window, cx, told_with(told, NewSession))
            .on_click(move |_, window, cx| new_session::open(&launcher, None, window, cx))
            .test_support()
            .track_focus(self.stop(Door::Begin))
            .into_any_element()
    }

    pub(super) fn waiting(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let view = self.cockpit.read(cx);
        let count = view.state().needs_you_count();
        if count == 0 {
            return None;
        }
        let chat = view.shown_session();
        let chat = chat.filter(|_| view.commit_read().is_none() && !view.panel_is_whole());
        let open = chat.and_then(|id| view.state().session(id));
        let in_sight =
            open.is_some_and(|session| view.state().section_of(session) == HomeKey::NeedsYou);
        let others = count > usize::from(in_sight);
        let worded = view.fit_widths().window >= measure::WORDED_FROM;
        let told = SharedString::from(say::window::need_you(count));
        let shown = match worded {
            true => told.clone(),
            false => SharedString::from(count.to_string()),
        };
        let keys = worded.then(|| key_caps(&NextNeedsYou, window, cx));
        let bright = cx.theme().foreground;
        let waiting = door(ids::TITLE_WAITING, told, false, window, cx)
            .text_color(bright)
            .font_medium()
            .children(others.then(|| dot(fill::waiting(cx))))
            .child(figures(ids::title_waiting_count(), shown))
            .children(keys.flatten());
        let next = told_with(say::window::next_that_needs_you(), NextNeedsYou);
        let waiting = hinted(waiting, false, window, cx, next)
            .on_click(|_, window, cx| window.dispatch_action(Box::new(NextNeedsYou), cx))
            .test_support()
            .track_focus(self.stop(Door::Waiting));
        Some(frame(cx).child(waiting).into_any_element())
    }

    pub(super) fn limits(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let view = self.cockpit.read(cx);
        if view.fit_widths().window < measure::LIMITS_FROM {
            return None;
        }
        let limits = home::limits_now(view);
        if limits.is_empty() {
            return None;
        }
        let spoken: Vec<&str> = limits.iter().map(|(told, _)| told.as_ref()).collect();
        let spoken = SharedString::from(spoken.join(", "));
        let is_open = view.view() == CenterView::Settings;
        let usage = self.cockpit.clone();
        let told = limits.into_iter().map(|(told, _)| div().child(told));
        let limits = door(ids::STRIP_LIMITS, spoken, false, window, cx)
            .gap(measure::DOOR_PAD)
            .type_caption()
            .tabular()
            .children(told);
        let limits = hinted(limits, is_open, window, cx, named(say::usage::usage()))
            .on_click(move |_, _, cx| usage.update(cx, |cockpit, cx| cockpit.show_usage(cx)))
            .test_support()
            .track_focus(self.stop(Door::Limits));
        Some(frame(cx).child(limits).into_any_element())
    }

    pub(super) fn tools(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let finder = self.cockpit.clone();
        let search = door(ids::STRIP_SEARCH, say::sidebar::search(), false, window, cx);
        let search = square(search).child(inline_icon(IconName::Search));
        let hint = told_with(say::sidebar::search(), OpenPalette);
        let search = hinted(search, false, window, cx, hint)
            .on_click(move |_, window, cx| command_palette::open(&finder, window, cx))
            .test_support()
            .track_focus(self.stop(Door::Search));
        let view = self.cockpit.read(cx);
        let panel = match view.view() {
            CenterView::Home => Some((say::home::overview(), IconName::PanelRight)),
            CenterView::Session | CenterView::Code if view.panel_shown() => {
                Some((say::session::hide_panel(), IconName::PanelRightClose))
            }
            CenterView::Session | CenterView::Code => {
                Some((say::session::show_panel(), IconName::PanelRightOpen))
            }
            _ => None,
        };
        let panel = panel.map(|(told, icon): (&'static str, IconName)| {
            let panel = door(ids::STRIP_PANEL, told, false, window, cx);
            let panel = square(panel).child(inline_icon(icon));
            hinted(panel, false, window, cx, told_with(told, TogglePanel))
                .on_click(|_, window, cx| window.dispatch_action(Box::new(TogglePanel), cx))
                .test_support()
                .track_focus(self.stop(Door::Panel))
        });
        frame(cx).child(search).children(panel).into_any_element()
    }
}
