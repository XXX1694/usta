use ade_core::{Folder, QueueDo, QueueStep, Variant, VariantGroup, VariantGroupId, VariantsDo};
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Entity, SharedString, Window, div};

use super::grid::Grid;
use super::words::{day, is_at_work};
use super::{Taking, VariantsPage};
use crate::cockpit::Cockpit;
use crate::dialogs::{self, Question, Weight};
use crate::ids;
use crate::tokens::{Type, press, space, variants as measure};
use crate::widgets::Idle as _;
use crate::words::Words as _;

fn may_be_taken(group: &VariantGroup, variant: &Variant, cockpit: &Cockpit) -> bool {
    let is_there = match variant.folder {
        Folder::ComesBack(_) => false,
        Folder::Gone(_) | Folder::NotBack(_) => variant.kept.is_some(),
        Folder::Here | Folder::Stays(_) | Folder::WithThePerson => true,
    };
    let was_begun = variant.course.step != QueueStep::Skipped;
    let is_taken = group.chosen == Some(variant.no);
    !is_at_work(variant, cockpit) && was_begun && is_there && !is_taken
}

fn takes(page: &Entity<VariantsPage>, group: VariantGroupId, no: u8, cx: &mut App) {
    page.update(cx, |page, cx| {
        if page.taking.is_some() {
            return;
        }
        let Some(known) = page.group(cx) else {
            return;
        };
        page.taking = Some(Taking { no, known });
        let wants = QueueDo::Variants(VariantsDo::Take { group, no });
        let heard = page
            .cockpit
            .update(cx, |cockpit, cx| cockpit.is_heard_by_the_queue(wants, cx));
        cx.spawn(async move |page, cx| {
            let is_heard = heard.await;
            let _ = page.update(cx, |page, cx| {
                if !is_heard && page.cockpit.read(cx).is_at_a_host() {
                    page.taking = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    });
}

pub(super) fn wants_to_take(
    page: &Entity<VariantsPage>,
    no: u8,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(group) = page.read(cx).group(cx) else {
        return;
    };
    let id = group.id;
    let cockpit = page.read(cx).cockpit.read(cx);
    let mut others = group.variants.iter().filter(|other| other.no != no);
    if !others.any(|other| is_at_work(other, cockpit)) {
        return takes(page, id, no, cx);
    }
    let question = Question {
        title: say::variants::take_and_stop(no).into(),
        note: say::variants::still_at_work().into(),
        answer: say::variants::take_it(),
        weight: Weight::Usual,
    };
    let page = page.clone();
    dialogs::ask(question, window, cx, move |_, cx| takes(&page, id, no, cx));
}

pub(crate) fn asks_to_take_none(
    cockpit: &Entity<Cockpit>,
    group: VariantGroupId,
    all: usize,
    window: &mut Window,
    cx: &mut App,
) {
    let view = cockpit.read(cx);
    let known = view.state().ways().group(group);
    let works = known.is_some_and(|it| it.variants.iter().any(|one| is_at_work(one, view)));
    let note = match works {
        true => say::variants::still_at_work(),
        false => say::variants::kept_for_a_week(),
    };
    let question = Question {
        title: say::variants::take_none_question(all).into(),
        note: note.into(),
        answer: say::variants::take_none_yes(),
        weight: Weight::Usual,
    };
    let cockpit = cockpit.clone();
    dialogs::ask(question, window, cx, move |_, cx| {
        cockpit.update(cx, |cockpit, cx| {
            cockpit.tells_the_variants(VariantsDo::TakeNone(group), cx);
            cockpit.show_home(cx);
        });
    });
}

fn foot(
    page: &VariantsPage,
    group: &VariantGroup,
    variant: &Variant,
    grid: Grid,
    cx: &Context<VariantsPage>,
) -> Div {
    let theme = cx.theme();
    let (no, session) = (variant.no, variant.session);
    let is_taken = group.chosen == Some(no);
    let may = may_be_taken(group, variant, page.cockpit.read(cx)) && page.taking.is_none();
    let entity = cx.entity();
    let is_offered = may && variant.proof.checks.fell().is_none();
    let works = is_at_work(variant, page.cockpit.read(cx));
    let take = (!is_taken).then(|| {
        Button::new(ids::variant_take(no))
            .label(say::variants::take_this())
            .map(|button| match is_offered {
                true => button.offered(theme.foreground, cx),
                false => button.word(theme.foreground, cx),
            })
            .idle(cx, !may)
            .when(works, |button| button.tooltip(say::variants::still_works()))
            .on_click(move |_, window, cx| wants_to_take(&entity, no, window, cx))
    });
    let taken = is_taken.then(|| {
        let told = SharedString::from(say::variants::taken());
        div()
            .px(press::PAD)
            .type_body()
            .text_color(theme.muted_foreground)
            .child(told.clone())
            .test_text(told)
    });
    let opens = page.cockpit.clone();
    let chat = (grid.column >= measure::CHAT_FITS.px()).then(|| {
        Button::new(ids::variant_chat(no))
            .label(say::variants::open_the_chat())
            .word(theme.muted_foreground, cx)
            .on_click(move |_, _, cx| {
                opens.update(cx, |cockpit, cx| cockpit.open_chat(session, cx));
            })
    });
    h_flex()
        .gap(space::S2)
        .ml(-press::PAD)
        .children(take)
        .children(taken)
        .children(chat)
}

fn did_not_come_back(group: &VariantGroup) -> Option<String> {
    let mut others = group.others();
    let stuck = others.find(|other| matches!(other.folder, Folder::NotBack(_)))?;
    Some(say::variants::did_not_come_back(stuck.no))
}

fn leave(group: &VariantGroup) -> Option<String> {
    if let Some(told) = did_not_come_back(group) {
        return Some(told);
    }
    let last = group.others().filter_map(|other| other.kept.as_ref());
    let last = last.max_by_key(|kept| kept.leaves_at)?;
    let are_here = group.others().any(|it| !it.folder.is_gone());
    let until = day(last.comes_back_until());
    Some(match are_here {
        true => say::variants::folders_leave(day(last.leaves_at), until),
        false => say::variants::left_already(until),
    })
}

pub(super) fn feet(
    page: &VariantsPage,
    group: &VariantGroup,
    grid: Grid,
    _: &mut Window,
    cx: &Context<VariantsPage>,
) -> Div {
    let theme = cx.theme();
    let told = group.is_decided().then(|| leave(group)).flatten();
    let told = told.map(|told| {
        let told = SharedString::from(told);
        div()
            .pb(space::S3)
            .pl(grid
                .names
                .map_or(gpui_kit::Pixels::ZERO, |names| names + measure::GAP))
            .type_meta()
            .text_color(theme.muted_foreground)
            .child(told.clone())
            .test_text(told)
    });
    let names = grid.names.map(|names| div().flex_none().w(names));
    let columns = group.variants.iter().map(|variant| {
        div()
            .flex_none()
            .w(grid.column)
            .child(foot(page, group, variant, grid, cx))
    });
    v_flex()
        .flex_none()
        .w_full()
        .px(grid.edge)
        .border_t_1()
        .border_color(theme.border)
        .child(
            h_flex()
                .w_full()
                .h(measure::FOOT)
                .gap(measure::GAP)
                .children(names)
                .children(columns),
        )
        .children(told)
}
