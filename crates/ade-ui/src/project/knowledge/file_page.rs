use std::path::Path;

use ade_project::knowledge::Places;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::Textarea;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, TestSupportExt, div};

use super::ProjectView;
use super::file::{FilePage, Said};
use crate::fill;
use crate::format::home_path;
use crate::ids;
use crate::page::{self, Leaf};
use crate::tokens::{Type, press, radius, space};
use crate::voice::{Spoken as _, Spot};
use crate::words::Words as _;

pub(super) fn page_of(
    page: &FilePage,
    places: Option<&Places>,
    leaf: Leaf,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let named = |file: &Path| places.map_or_else(|| home_path(file), |places| places.name_of(file));
    let theme = cx.theme();
    let is_kept = !page.can_be_written();
    let is_raced = page.said == Some(Said::ChangedOutside);
    let is_a_draft = page.said == Some(Said::DraftIsBack);
    let back = Button::new(ids::KNOWLEDGE_BACK)
        .icon(IconName::ArrowLeft)
        .label(say::knowledge::back())
        .word(theme.muted_foreground, cx)
        .on_click(cx.listener(|this, _, _, cx| this.close_knowledge(cx)));
    let place = page.opens.file.as_deref().map(named);
    let place = place.filter(|place| *place != page.opens.name);
    let goes_to = page
        .opened
        .as_ref()
        .and_then(|opened| opened.leads_to.as_deref());
    let goes_to = goes_to.map(|file| say::knowledge::leads_to(named(file)));
    let told = [page.only_read.clone(), goes_to].into_iter().flatten();
    let head = v_flex()
        .w_full()
        .child(h_flex().ml(-press::PAD).child(back))
        .child(
            div()
                .type_title()
                .truncate()
                .child(SharedString::from(page.opens.name.clone())),
        )
        .children(place.map(|place| page::hint(place, cx).truncate()))
        .children(told.map(|said| page::hint(said, cx)));
    let text = div()
        .id(ids::KNOWLEDGE_TEXT)
        .w_full()
        .rounded(radius::LG)
        .bg(fill::inset(cx))
        .p(space::S3)
        .child(
            Textarea::new(&page.text)
                .aria_label(page.opens.name.clone())
                .appearance(false)
                .readonly(is_kept)
                .type_code(),
        )
        .spoken(Spot::text(ids::KNOWLEDGE_TEXT, &page.text), cx)
        .test_support();
    let said = page.said.as_ref().map(|said| {
        let (said, ink) = match said {
            Said::Saved => (
                say::knowledge::new_sessions_see_it().to_owned(),
                theme.muted_foreground,
            ),
            Said::DraftIsBack => (
                say::knowledge::draft_is_back().to_owned(),
                theme.muted_foreground,
            ),
            Said::ChangedOutside => (say::knowledge::changed_outside().to_owned(), theme.danger),
            Said::Failed(why) => (why.clone(), theme.danger),
        };
        page::remark(leaf, ids::KNOWLEDGE_NOTE, said, ink)
    });
    let actions = h_flex()
        .gap(space::S2)
        .when(is_raced, |row| {
            row.child(
                Button::new(ids::KNOWLEDGE_THEIRS)
                    .label(say::knowledge::take_theirs())
                    .word(theme.foreground, cx)
                    .on_click(cx.listener(|this, _, window, cx| this.take_theirs(window, cx))),
            )
            .child(
                Button::new(ids::KNOWLEDGE_MINE)
                    .label(say::knowledge::keep_mine())
                    .word(theme.foreground, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.keep_mine(cx))),
            )
        })
        .when(!is_raced, |row| {
            let is_idle = !page.has_moved || page.is_saving;
            row.child(
                Button::new(ids::KNOWLEDGE_SAVE)
                    .label(say::common::save())
                    .commit(is_idle, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.save_knowledge(cx))),
            )
        })
        .when(is_a_draft, |row| {
            row.child(
                Button::new(ids::KNOWLEDGE_DROP)
                    .label(say::knowledge::drop_the_draft())
                    .word(theme.foreground, cx)
                    .on_click(cx.listener(|this, _, window, cx| this.take_theirs(window, cx))),
            )
        });
    v_flex()
        .w_full()
        .child(leaf.row(head).pt(space::S6))
        .child(leaf.row(text).pt(space::S4))
        .children(said)
        .when(!is_kept, |body| body.child(leaf.row(actions).pt(space::S4)))
        .into_any_element()
}
