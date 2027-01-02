use std::path::PathBuf;

use ade_core::{Judging, Variant, VariantGroup, VariantPicture, WhatIsJudged, time};
use ade_words as say;
use chrono::TimeDelta;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Hsla, ObjectFit, Role, SharedString, TestSupportExt, div, img,
};

use super::VariantsPage;
use super::grid::Grid;
use super::words::{self, dollars, is_at_work, lasted, models, state};
use crate::session::shelf::open_large;
use crate::tokens::{Type, motion as timing, radius, size, space, variants as measure};
use crate::widgets::{diff_stat, inline_icon};
use crate::{fill, ids, motion};

fn said_in(ink: Hsla, text: impl Into<SharedString>) -> AnyElement {
    let text = text.into();
    div()
        .type_body()
        .text_color(ink)
        .child(text.clone())
        .test_text(text)
        .into_any_element()
}

fn quiet(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    said_in(cx.theme().muted_foreground, text)
}

fn below(text: String, ink: Hsla) -> AnyElement {
    let text = SharedString::from(text);
    div()
        .type_meta()
        .tabular()
        .text_color(ink)
        .child(text.clone())
        .test_text(text)
        .into_any_element()
}

pub(super) fn name(page: &VariantsPage, variant: &Variant, cx: &App) -> Div {
    let no = variant.no;
    let number = div()
        .type_title()
        .text_color(match page.at == Some(no) {
            true => cx.theme().foreground,
            false => fill::idle(cx),
        })
        .child(SharedString::from(no.to_string()));
    h_flex()
        .gap(space::S2)
        .items_baseline()
        .child(number)
        .child(
            div()
                .min_w_0()
                .truncate()
                .type_body()
                .font_medium()
                .child(SharedString::from(models(variant))),
        )
}

pub(super) fn head(
    page: &VariantsPage,
    group: &VariantGroup,
    variant: &Variant,
    _: Grid,
    cx: &Context<VariantsPage>,
) -> AnyElement {
    let theme = cx.theme();
    let (no, session) = (variant.no, variant.session);
    let cockpit = page.cockpit.read(cx);
    let told = state(variant, cockpit, time::now());
    let models = models(variant);
    let spoken = say::variants::spoken(no, &models, &told);
    let hint = SharedString::from(variant.hint.clone());
    let name = name(page, variant, cx);
    let opens = page.cockpit.clone();
    v_flex()
        .id(ids::variant_head(no))
        .role(Role::ColumnHeader)
        .aria_label(spoken)
        .w_full()
        .gap(space::S1)
        .cursor_pointer()
        .rounded(radius::MD)
        .on_click(move |_, _, cx| {
            opens.update(cx, |cockpit, cx| cockpit.open_chat(session, cx));
        })
        .child(name)
        .when(!hint.is_empty(), |head| {
            head.child(
                div()
                    .type_meta()
                    .line_clamp(measure::HINT_LINES)
                    .text_color(theme.muted_foreground)
                    .child(hint.clone())
                    .test_text(hint),
            )
        })
        .child(
            div()
                .type_meta()
                .line_clamp(measure::HINT_LINES)
                .text_color(match group.chosen == Some(no) {
                    true => theme.foreground,
                    false => theme.muted_foreground,
                })
                .child(SharedString::from(told.clone()))
                .test_text(told),
        )
        .test_support()
        .into_any_element()
}

fn is_judged_now(group: &VariantGroup, no: u8, what: WhatIsJudged) -> bool {
    group.judging == Some(Judging { no, what })
}

pub(super) fn picture(
    _: &VariantsPage,
    group: &VariantGroup,
    variant: &Variant,
    grid: Grid,
    cx: &Context<VariantsPage>,
) -> AnyElement {
    let theme = cx.theme();
    let no = variant.no;
    let frame = |inside: AnyElement| {
        v_flex()
            .id(ids::variant_picture(no))
            .w_full()
            .h(grid.picture())
            .overflow_hidden()
            .rounded(radius::LG)
            .border_1()
            .border_color(theme.border)
            .child(inside)
    };
    let words = |told: String| {
        let told = SharedString::from(told);
        let line = div()
            .p(space::S3)
            .type_meta()
            .text_color(theme.muted_foreground)
            .child(told.clone())
            .test_text(told);
        frame(line.into_any_element())
            .test_support()
            .into_any_element()
    };
    match &variant.proof.picture {
        VariantPicture::Taken { file, .. } => {
            let file = PathBuf::from(file);
            let is_there = file.is_absolute();
            let shown = match is_there {
                true => img(file.clone()),
                false => img(SharedString::from(file.to_string_lossy().into_owned())),
            };
            let shown = shown.size_full().rounded(radius::LG);
            let shown = shown.object_fit(ObjectFit::Cover);
            let all = VariantsPage::pictures(group);
            let shown = div().size_full().child(shown);
            let id = ids::variant_picture_comes(no);
            frame(motion::entering_in(timing::WORDS_COME, shown, id, cx))
                .role(Role::Image)
                .aria_label(say::variants::variant(no))
                .when(is_there, |picture| {
                    picture
                        .cursor_pointer()
                        .on_click(move |_, window, cx| open_large(&all, &file, window, cx))
                })
                .test_support()
                .into_any_element()
        }
        VariantPicture::Missing(why) => words(words::no_picture(why)),
        VariantPicture::NotYet => words(match is_judged_now(group, no, WhatIsJudged::Picture) {
            true => say::variants::being_snapped().to_owned(),
            false => say::variants::after_all().to_owned(),
        }),
    }
}

pub(super) fn said(
    page: &VariantsPage,
    _: &VariantGroup,
    variant: &Variant,
    _: Grid,
    cx: &Context<VariantsPage>,
) -> AnyElement {
    let is_over = !is_at_work(variant, page.cockpit.read(cx));
    match &variant.proof.said {
        Some(said) => {
            let said = SharedString::from(said.clone());
            div()
                .type_body()
                .line_clamp(measure::SAID_LINES)
                .child(said.clone())
                .test_text(said)
                .into_any_element()
        }
        None if is_over => quiet(say::variants::said_nothing(), cx),
        None => div().into_any_element(),
    }
}

fn verdict(group: &VariantGroup, variant: &Variant) -> (Option<bool>, String) {
    match is_judged_now(group, variant.no, WhatIsJudged::Checks) {
        true => (None, say::variants::being_checked().to_owned()),
        false => words::checks(&variant.proof.checks),
    }
}

pub(super) fn checks(
    _: &VariantsPage,
    group: &VariantGroup,
    variant: &Variant,
    _: Grid,
    cx: &Context<VariantsPage>,
) -> AnyElement {
    let theme = cx.theme();
    let (passed, told) = verdict(group, variant);
    let sign = passed.map(|passed| match passed {
        true => inline_icon(IconName::Check).text_color(theme.success),
        false => inline_icon(IconName::X).text_color(theme.danger),
    });
    let sign = sign.map(|sign| h_flex().flex_none().h(size::BODY_LINE).child(sign));
    let told = match passed {
        Some(_) => said_in(theme.foreground, told),
        None => quiet(told, cx),
    };
    let touched = words::touched(&variant.proof.touched).into_iter();
    let touched = touched.map(|told| below(told, theme.foreground));
    h_flex()
        .w_full()
        .items_start()
        .gap(space::S2)
        .children(sign)
        .child(v_flex().min_w_0().child(told).children(touched))
        .into_any_element()
}

pub(super) fn size(
    _: &VariantsPage,
    _: &VariantGroup,
    variant: &Variant,
    _: Grid,
    cx: &Context<VariantsPage>,
) -> AnyElement {
    match variant.proof.size {
        Some(size) if size.files == 0 => quiet(say::variants::no_changes(), cx),
        Some(size) => {
            let files = usize::try_from(size.files).unwrap_or_default();
            h_flex()
                .flex_wrap()
                .gap_x(space::S3)
                .child(said_in(cx.theme().foreground, say::count::files(files)))
                .child(diff_stat(size.added, size.removed, true, cx))
                .into_any_element()
        }
        None => div().into_any_element(),
    }
}

pub(super) fn time(
    _: &VariantsPage,
    _: &VariantGroup,
    variant: &Variant,
    _: Grid,
    cx: &Context<VariantsPage>,
) -> AnyElement {
    let course = &variant.course;
    if course.worked() <= TimeDelta::zero() {
        return div().into_any_element();
    }
    let waited = |time: TimeDelta, told: fn(String) -> String| {
        (time >= TimeDelta::minutes(1))
            .then(|| below(told(lasted(time)), cx.theme().muted_foreground))
    };
    let person = waited(course.waited_for_the_person(), |time| {
        say::variants::waited_for_you(time)
    });
    let plan = waited(course.waited_for_the_plan(), |time| {
        say::variants::waited_for_the_plan(time)
    });
    v_flex()
        .child(said_in(cx.theme().foreground, lasted(course.worked())))
        .children(person)
        .children(plan)
        .into_any_element()
}

pub(super) fn cost(
    _: &VariantsPage,
    _: &VariantGroup,
    variant: &Variant,
    _: Grid,
    cx: &Context<VariantsPage>,
) -> AnyElement {
    match variant.proof.dollars {
        Some(spent) => said_in(cx.theme().foreground, dollars(spent)),
        None if variant.course.step.is_over() => quiet(say::variants::cost_not_seen(), cx),
        None => div().into_any_element(),
    }
}

pub(super) fn asked(
    _: &VariantsPage,
    _: &VariantGroup,
    variant: &Variant,
    _: Grid,
    cx: &Context<VariantsPage>,
) -> AnyElement {
    match variant.course.asked {
        0 => quiet(say::variants::never_asked(), cx),
        times => {
            let times = usize::try_from(times).unwrap_or_default();
            said_in(cx.theme().foreground, say::variants::asked_times(times))
        }
    }
}
