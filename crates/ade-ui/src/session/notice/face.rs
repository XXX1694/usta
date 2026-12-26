use ade_bridge::readiness::{ClaudeCode, Readiness, Step};
use ade_core::{ModelChoice, TaskSession, Trouble};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, AnyElement, App, Context, Div, Role, SharedString, TestSupportExt, div};

use super::guests::what_to_run;
use super::{Stands, waits_for_the_terminal};
use crate::emblem::emblem;
use crate::fill;
use crate::ids;
use crate::readiness::mend;
use crate::session::SessionView;
use crate::session::controls::model_menu;
use crate::session::sheet::Sheet;
use crate::tokens::{Type, press, radius, size, space};
use crate::trouble::{Act, Told};
use crate::widgets::{inline_icon, mono};
use crate::words::Words as _;

const UNNAMED: &str = "unknown";

pub(crate) struct Face {
    pub told: Told,
    pub sign: IconName,
    pub waits: bool,
    pub answers: Vec<AnyElement>,
    pub starts_with_a_word: bool,
    pub raw: Option<String>,
    pub command: Option<SharedString>,
    pub to_copy: Option<SharedString>,
}

pub(crate) fn face(face: Face, sheet: Sheet, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let ink = match face.waits {
        true => fill::waiting(cx),
        false => theme.muted_foreground,
    };
    let named = SharedString::from(face.told.headline.clone());
    let sign = emblem(
        ids::SESSION_NOTICE_SIGN.into(),
        face.sign,
        named.clone(),
        size::LIVING_LINE.px(),
        ink,
    )
    .test_support();
    let (beside, inline) = sheet.placed(sign.into_any_element());
    let words = v_flex()
        .w_full()
        .min_w_0()
        .child(
            h_flex()
                .gap(space::S2)
                .children(inline)
                .child(div().min_w_0().type_living().font_medium().child(named)),
        )
        .child(
            div()
                .type_body()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(face.told.advice)),
        );
    let body = v_flex()
        .id(ids::SESSION_NOTICE)
        .w_full()
        .gap(space::S3)
        .pb(space::S3)
        .child(words)
        .children(face.raw.map(|raw| spelled(raw, cx)))
        .children(face.command.map(|line| what_runs(line, cx)))
        .children(face.to_copy.map(|line| mend::to_copy(line, cx)))
        .child(answers(face.answers, face.starts_with_a_word))
        .test_support();
    sheet.row(beside, body).pt(space::S2).into_any_element()
}

fn answers(answers: Vec<AnyElement>, starts_with_a_word: bool) -> Div {
    h_flex()
        .w_full()
        .when(starts_with_a_word, |row| row.ml(-press::PAD))
        .flex_wrap()
        .gap(space::S1)
        .children(answers)
}

fn what_runs(line: SharedString, cx: &App) -> AnyElement {
    mend::shown(line.clone(), cx)
        .id(ids::SESSION_NOTICE_COMMAND)
        .role(Role::Group)
        .aria_label(line)
        .test_support()
        .into_any_element()
}

fn step_of(act: Act, readiness: &Readiness) -> Option<Step> {
    match act {
        Act::SignIn => Some(Step::SignIn),
        Act::Install if matches!(readiness.claude, ClaudeCode::Outdated(_)) => Some(Step::Update),
        Act::Install => Some(Step::Install),
        _ => None,
    }
}

fn spelled(raw: String, cx: &App) -> AnyElement {
    div()
        .id(ids::SESSION_NOTICE_RAW)
        .w_full()
        .max_h(size::ASKED_LEAST)
        .overflow_y_scroll()
        .rounded(radius::LG)
        .bg(fill::inset(cx))
        .px(space::S4)
        .py(space::S3)
        .child(
            mono(raw, cx)
                .w_full()
                .text_color(cx.theme().muted_foreground),
        )
        .test_support()
        .into_any_element()
}

fn raw_words(trouble: &Trouble) -> Option<String> {
    let mut lines: Vec<String> = trouble.said.iter().cloned().collect();
    lines.extend(trouble.code.iter().filter(|code| *code != UNNAMED).cloned());
    (!lines.is_empty()).then(|| lines.join("\n"))
}

impl SessionView {
    pub(super) fn drawn(
        &self,
        session: &TaskSession,
        stands: Stands,
        is_open: bool,
        written: bool,
        sheet: Sheet,
        cx: &Context<Self>,
    ) -> AnyElement {
        let Stands {
            told,
            acts,
            sign,
            waits,
        } = stands;
        let cockpit = self.cockpit.read(cx);
        let busy = cockpit.is_being_heard(session.id);
        let leads_there = acts.main.is_some_and(Act::leads_to_the_terminal);
        let is_there =
            leads_there && self.notice.types_there && cockpit.sees_the_agent(session.id, cx);
        let is_first = !written || waits_for_the_terminal(cockpit, session, cx);
        let readiness = cockpit.readiness();
        let command = acts
            .main
            .and_then(|act| step_of(act, readiness))
            .map(|step| step.line(readiness).into());
        let to_copy = what_to_run(session);
        let main = acts.main.map(|act| {
            let id = match act {
                Act::InstallHooks => ids::SESSION_INSTALL_HOOKS,
                _ => ids::SESSION_NOTICE_MAIN,
            };
            let button = Button::new(id).label(act.label());
            let button = match &self.notice.first {
                Some(focus) => button.track_focus(focus),
                None => button,
            };
            let button = match (acts.rests || busy, is_first) {
                _ if is_there => button.commit(true, cx),
                (true, _) => button.at_rest(cx).px(press::PAD),
                (false, true) => button.commit(false, cx),
                (false, false) => button.offered(cx.theme().foreground, cx),
            };
            let button = button.when(acts.rests, |button| {
                button.tooltip(say::session::try_before_reset())
            });
            self.answering(button, act, session, cx)
        });
        let also = acts.also.map(|act| {
            let button = Button::new(ids::SESSION_NOTICE_ALSO)
                .label(act.label())
                .word(cx.theme().foreground, cx);
            self.answering(button, act, session, cx)
        });
        let raw = session.trouble.as_ref().and_then(raw_words);
        let since = session.trouble.as_ref().map(|trouble| trouble.since);
        let details = since.filter(|_| raw.is_some()).map(|since| {
            Button::new(ids::SESSION_NOTICE_DETAILS)
                .label(if is_open {
                    say::common::hide_details()
                } else {
                    say::common::details()
                })
                .word(cx.theme().muted_foreground, cx)
                .on_click(cx.listener(move |view, _, _, cx| view.toggle_details(since, cx)))
                .into_any_element()
        });
        let id = session.id;
        let copy = is_open.then(|| {
            Button::new(ids::SESSION_NOTICE_COPY)
                .label(say::common::copy_details())
                .word(cx.theme().muted_foreground, cx)
                .on_click(cx.listener(move |view, _, window, cx| view.copy_details(id, window, cx)))
                .into_any_element()
        });
        let drawn = Face {
            told,
            sign,
            waits,
            starts_with_a_word: acts.rests || busy || is_there || acts.main.is_none(),
            answers: [main, also, details, copy].into_iter().flatten().collect(),
            raw: raw.filter(|_| is_open),
            command,
            to_copy,
        };
        face(drawn, sheet, cx)
    }

    fn answering(
        &self,
        button: Button,
        act: Act,
        session: &TaskSession,
        cx: &Context<Self>,
    ) -> AnyElement {
        let id = session.id;
        if act == Act::PickModel {
            return button
                .child(
                    div()
                        .ml(-press::NEARER)
                        .mr(-press::NEARER)
                        .child(inline_icon(IconName::ChevronDown)),
                )
                .dropdown_menu_with_anchor(
                    Anchor::BottomLeft,
                    model_menu(
                        cx.entity(),
                        session.model.as_deref().and_then(ModelChoice::named),
                    ),
                )
                .into_any_element();
        }
        button
            .on_click(cx.listener(move |view, _, window, cx| view.act(id, act, window, cx)))
            .into_any_element()
    }
}
