use std::time::Instant;

use ade_core::{HintsSeen, Prefs, Surface, TracePayload};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Entity, Global, IntoElement, Role, SharedString, TestSupportExt, Window, div,
};

use crate::cockpit::{CenterView, Cockpit, HomeKey, PanelTab};
use crate::demo;
use crate::ids;
use crate::key_caps::first_keys;
use crate::motion::{Reveal, entering_in, now};
use crate::prefs;
use crate::shortcuts::NextNeedsYou;
use crate::tokens::{Type, motion, size, space};
use crate::widgets::inline_icon;
use crate::words::Words as _;

const PLAN_TOOL: &str = "ExitPlanMode";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tip {
    Answer,
    NextNeedsYou,
    AskAboutALine,
    TouchTheScreen,
}

#[derive(Default)]
struct Tips {
    are_shown: bool,
    last: Option<Tip>,
    left: Option<(Tip, Instant)>,
}

impl Global for Tips {}

pub fn begin(cx: &mut App) {
    cx.default_global::<Tips>().are_shown = true;
}

impl Tip {
    pub const ALL: [Tip; 4] = [
        Tip::Answer,
        Tip::NextNeedsYou,
        Tip::AskAboutALine,
        Tip::TouchTheScreen,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Tip::Answer => "answer",
            Tip::NextNeedsYou => "next-needs-you",
            Tip::AskAboutALine => "ask-about-a-line",
            Tip::TouchTheScreen => "touch-the-screen",
        }
    }

    fn said(self, window: &Window) -> SharedString {
        let keys = first_keys(&NextNeedsYou, window);
        match self {
            Tip::Answer => keys
                .map_or_else(
                    || say::tips::answer_without_keys().to_owned(),
                    say::tips::answer,
                )
                .into(),
            Tip::NextNeedsYou => keys
                .map_or_else(
                    || say::tips::next_needs_you_without_keys().to_owned(),
                    say::tips::next_needs_you,
                )
                .into(),
            Tip::AskAboutALine => say::tips::ask_about_a_line().into(),
            Tip::TouchTheScreen => say::tips::touch_the_screen().into(),
        }
    }

    fn is_wanted(self, cockpit: &Cockpit) -> bool {
        let state = cockpit.state();
        let shown = cockpit.shown_session();
        let beside = |tab| shown.is_some() && cockpit.panel_shown() && cockpit.panel_tab() == tab;
        match self {
            Tip::Answer => {
                let timeline = shown.and_then(|id| state.timeline(id));
                let asked = timeline.and_then(|it| it.event(it.awaiting_user()?.key()));
                cockpit.view() == CenterView::Session
                    && asked.is_some_and(|event| {
                        matches!(&event.payload, TracePayload::Permission { tool, asked, .. }
                            if tool != PLAN_TOOL && !asked.as_ref().is_some_and(|asked| asked.in_terminal))
                    })
            }
            Tip::NextNeedsYou => {
                let mut others = state.sessions().iter().filter(|it| Some(it.id) != shown);
                shown.is_some()
                    && cockpit.sidebar_shown()
                    && others.any(|other| HomeKey::of(other) == HomeKey::NeedsYou)
            }
            Tip::AskAboutALine => {
                let view = shown.and_then(|id| cockpit.git_of(state.session(id)?));
                beside(PanelTab::Changes)
                    && view.is_some_and(|view| view.files.iter().any(|file| !file.hunks.is_empty()))
            }
            Tip::TouchTheScreen => {
                let session = shown.and_then(|id| state.session(id));
                let held = session.zip(cockpit.active_surface());
                beside(PanelTab::Preview)
                    && held.is_some_and(|(session, surface)| {
                        matches!(surface, Surface::IosSim | Surface::Android)
                            && !cockpit.agents_on(session, surface).is_empty()
                    })
            }
        }
    }
}

fn are_shown(cx: &App) -> bool {
    cx.try_global::<Tips>().is_some_and(|tips| tips.are_shown) && !demo::is_here(cx)
}

pub fn due(cockpit: &Entity<Cockpit>, cx: &App) -> Option<Tip> {
    let view = cockpit.read(cx);
    if !are_shown(cx) || view.fault_of_the_app(cx).is_some() {
        return None;
    }
    let seen = &prefs::read(cx).hints;
    let mut left = Tip::ALL.into_iter().filter(|tip| !seen.is_over(tip.name()));
    left.find(|tip| tip.is_wanted(view))
}

fn over(tip: Tip, cx: &mut App, tells: impl FnOnce(&mut Prefs)) {
    if !are_shown(cx) || prefs::read(cx).hints.is_over(tip.name()) {
        return;
    }
    let at = now(cx);
    cx.default_global::<Tips>().left = Some((tip, at));
    prefs::change(cx, tells);
}

pub(crate) fn did(tip: Tip, cx: &mut App) {
    over(tip, cx, |prefs| prefs.hints.did(tip.name()));
}

pub(crate) fn followed(tip: Tip, cx: &mut App) {
    if cx
        .try_global::<Tips>()
        .is_some_and(|tips| tips.last == Some(tip))
    {
        did(tip, cx);
    }
}

pub(crate) fn show_again(cx: &mut App) {
    cx.default_global::<Tips>().left = None;
    prefs::change(cx, |prefs| prefs.hints = HintsSeen::default());
}

fn crossed(tip: Tip, cx: &mut App) {
    over(tip, cx, |prefs| prefs.hints.cross(tip.name()));
}

#[derive(IntoElement)]
pub(crate) struct Line {
    tip: Tip,
    is_due: bool,
    left: Option<Instant>,
}

pub(crate) fn line(tip: Tip, cockpit: &Entity<Cockpit>, cx: &App) -> Option<Line> {
    let is_due = due(cockpit, cx) == Some(tip);
    let left = cx.try_global::<Tips>().and_then(|tips| tips.left);
    let left = left.filter(|(gone, _)| *gone == tip).map(|(_, at)| at);
    (is_due || left.is_some()).then_some(Line { tip, is_due, left })
}

impl RenderOnce for Line {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = ids::tip(self.tip.name());
        let since = self.left.filter(|_| !self.is_due);
        let reveal = Reveal::new(&id, self.is_due, since, window, cx);
        if !reveal.shown() {
            return div().into_any_element();
        }
        let (tip, quiet) = (self.tip, cx.theme().muted_foreground);
        if self.is_due && cx.global::<Tips>().last != Some(tip) {
            cx.global_mut::<Tips>().last = Some(tip);
        }
        let said = tip.said(window);
        let close = Button::new(ids::tip_close(tip.name()))
            .icon(IconName::X)
            .word(quiet, cx)
            .accessibility_label(say::tips::got_it())
            .on_click(move |_, _, cx| crossed(tip, cx));
        let line = h_flex()
            .id(id.clone())
            .w_full()
            .items_start()
            .gap(space::S2)
            .py(space::S2)
            .type_meta()
            .text_color(quiet)
            .role(Role::Status)
            .aria_label(said.clone())
            .child(
                h_flex()
                    .flex_none()
                    .h(size::META_LINE)
                    .child(inline_icon(IconName::Hand)),
            )
            .child(div().flex_1().min_w_0().child(said))
            .child(h_flex().flex_none().h(size::META_LINE).child(close))
            .test_support();
        let comes = entering_in(motion::BASE, div().w_full().child(line), id, cx);
        let folded: AnyElement = reveal.wrap(comes);
        folded
    }
}
