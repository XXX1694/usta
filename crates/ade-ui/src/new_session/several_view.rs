use ade_core::{Begins, Effort, MOST_VARIANTS, ModelChoice};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, SharedString, TestSupportExt, Window, div};

use super::NewSessionForm;
use super::several::{InTheWay, One, Several};
use crate::cockpit::Lacks;
use crate::folio::{blank, labelled, measure, parted};
use crate::format::disk;
use crate::motion::Reveal;
use crate::page::hint;
use crate::tokens::{Type, press, size, space, variants as lengths};
use crate::variants::bar;
use crate::widgets::Idle as _;
use crate::words::Words as _;
use crate::{fill, ids};

impl NewSessionForm {
    pub(super) fn offer_of_several(&self, cx: &Context<Self>) -> Option<Div> {
        let is_offered = self.offers_several(cx) && self.several.is_none();
        let offer = is_offered.then(|| {
            Button::new(ids::TRY_SEVERAL)
                .label(say::variants::try_several())
                .word(cx.theme().muted_foreground, cx)
                .ml(-press::PAD)
                .on_click(cx.listener(|form, _, window, cx| form.try_several(window, cx)))
        })?;
        Some(labelled("", h_flex().w_full().child(offer), cx))
    }

    fn model_of(&self, one: &One, cx: &Context<Self>) -> impl IntoElement + use<> {
        let (key, model, effort) = (one.key, one.model, one.effort);
        let form = cx.weak_entity();
        Button::new(ids::variant_model(key))
            .label([model.label(), effort.label()].join(" · "))
            .control(cx)
            .opens(cx)
            .flex_none()
            .dropdown_menu(move |menu, _, _| {
                let menu = menu.label(say::settings::model());
                let menu = ModelChoice::ALL.into_iter().fold(menu, |menu, to| {
                    let form = form.clone();
                    let item = PopupMenuItem::new(to.label()).checked(to == model);
                    menu.item(item.on_click(move |_, _, cx| {
                        let set = |one: &mut One| one.model = to;
                        form.update(cx, |form, cx| form.sets_one(key, set, cx)).ok();
                    }))
                });
                let menu = menu.separator().label(say::settings::effort());
                Effort::ALL.into_iter().fold(menu, |menu, to| {
                    let form = form.clone();
                    let item = PopupMenuItem::new(to.label()).checked(to == effort);
                    menu.item(item.on_click(move |_, _, cx| {
                        let set = |one: &mut One| one.effort = to;
                        form.update(cx, |form, cx| form.sets_one(key, set, cx)).ok();
                    }))
                })
            })
    }

    fn line_of(&self, no: usize, one: &One, cx: &Context<Self>) -> impl IntoElement + use<> {
        let key = one.key;
        let hint = blank(ids::variant_hint(key), &one.hint).named(say::variants::do_differently());
        let out = Button::new(ids::variant_out(key))
            .ghost()
            .xsmall()
            .icon(IconName::X)
            .text_color(cx.theme().muted_foreground)
            .tooltip(say::variants::take_out(no))
            .flex_none()
            .on_click(cx.listener(move |form, _, window, cx| form.takes_out(key, window, cx)));
        let number = div()
            .flex_none()
            .type_meta()
            .tabular()
            .text_color(fill::idle(cx))
            .child(SharedString::from(no.to_string()));
        h_flex()
            .id(ids::variant_line(key))
            .w_full()
            .min_h(size::ROW_LG)
            .gap(space::S2)
            .child(number)
            .child(self.model_of(one, cx))
            .child(div().flex_1().min_w(lengths::HINT_WIDTH).child(hint))
            .child(out)
            .test_support()
    }

    pub(super) fn rows_of_several(
        &self,
        several: &Several,
        window: &Window,
        cx: &Context<Self>,
    ) -> Vec<Div> {
        let many = several.each.len();
        let copies = SharedString::from(say::variants::so_many_copies(many));
        let copies = div()
            .h(size::ROW_SM)
            .flex()
            .items_center()
            .type_meta()
            .child(copies.clone())
            .test_text(copies);
        let more = (many < MOST_VARIANTS).then(|| {
            Button::new(ids::VARIANTS_ADD)
                .label(say::variants::one_more())
                .word(cx.theme().muted_foreground, cx)
                .ml(-press::PAD)
                .on_click(cx.listener(|form, _, window, cx| form.one_more(window, cx)))
        });
        let lines = several.each.iter().zip(1..);
        let lines = lines.map(|(one, no)| {
            let id = ids::variant_line_opens(one.key);
            let opens = Reveal::new(&id, true, Some(one.since), window, cx);
            opens.wrap(self.line_of(no, one, cx))
        });
        let list = v_flex()
            .w_full()
            .children(lines)
            .children(more.map(|more| h_flex().child(more)));
        vec![
            labelled(say::new_session::runs_in(), copies, cx),
            labelled(say::variants::variants(), list, cx),
        ]
    }

    fn commit_or_go(&self, cx: &Context<Self>) -> Div {
        let ink = cx.theme().foreground;
        let commits = self.session_of_the_folder(cx).map(|id| {
            Button::new(ids::VARIANTS_COMMIT_FIRST)
                .label(say::variants::commit_first())
                .word(ink, cx)
                .on_click(cx.listener(move |form, _, window, cx| {
                    form.commits_first(id, window, cx);
                }))
        });
        let goes = Button::new(ids::VARIANTS_WITHOUT_THEM)
            .label(say::variants::start_without_them())
            .word(ink, cx)
            .on_click(cx.listener(|form, _, _, cx| {
                if let Some(several) = &mut form.several {
                    several.goes_without_them = true;
                }
                cx.notify();
            }));
        h_flex().ml(-press::PAD).children(commits).child(goes)
    }

    fn free_some(&self, cx: &Context<Self>) -> Div {
        let project = self.project;
        let frees = Button::new(ids::VARIANTS_FREE_SOME)
            .label(say::variants::free_some())
            .word(cx.theme().foreground, cx)
            .on_click(cx.listener(move |form, _, window, cx| {
                if let Some(project) = project {
                    form.frees_some(project, window, cx);
                }
            }));
        h_flex().ml(-press::PAD).child(frees)
    }

    fn obstacle(&self, cx: &Context<Self>) -> Option<Div> {
        let (told, acts) = match self.is_in_the_way()? {
            InTheWay::NotCommitted(files) => (
                say::variants::will_not_be_there(files),
                self.commit_or_go(cx),
            ),
            InTheWay::Lacks(Lacks::Copies { needed, free }) => (
                say::variants::too_few_copies(needed, free),
                self.free_some(cx),
            ),
            InTheWay::Lacks(Lacks::Space { needed, free }) => (
                say::variants::too_little_space(disk(needed), disk(free)),
                self.free_some(cx),
            ),
        };
        let told = SharedString::from(told);
        let body = v_flex()
            .id(ids::VARIANTS_IN_THE_WAY)
            .w_full()
            .pt(space::S2)
            .gap(space::S1)
            .child(
                div()
                    .type_meta()
                    .font_medium()
                    .child(told.clone())
                    .test_text(told),
            )
            .child(acts)
            .test_support();
        Some(labelled("", body, cx))
    }

    pub(super) fn costs_of_several(&self, several: &Several, cx: &Context<Self>) -> Vec<Div> {
        let models: Vec<ModelChoice> = several.each.iter().map(|one| one.model).collect();
        let forecast = several.before.as_ref().map(|it| it.forecast(&models));
        let forecast = forecast.map(|it| {
            let told = div().w_full().pt(space::S2).child(bar::told(&it, cx));
            labelled("", told, cx)
        });
        let refused = several.refused.map(|why| labelled("", hint(why, cx), cx));
        let rows = [self.obstacle(cx), forecast, refused];
        rows.into_iter().flatten().collect()
    }

    pub(super) fn answers_of_several(&self, several: &Several, cx: &Context<Self>) -> Div {
        let can = self.can_try(cx);
        let start = Button::new(ids::NEW_SESSION_START)
            .label(match several.is_sending {
                true => say::new_session::preparing().to_owned(),
                false => say::variants::start_all(several.each.len()),
            })
            .commit(!can, cx)
            .track_focus(&self.start_focus)
            .on_click(cx.listener(|form, _, window, cx| form.start_all(Begins::Now, window, cx)));
        let queue = Button::new(ids::VARIANTS_TO_THE_QUEUE)
            .label(say::variants::to_the_queue())
            .word(cx.theme().foreground, cx)
            .idle(cx, !can)
            .on_click(cx.listener(|form, _, window, cx| {
                form.start_all(Begins::InLine, window, cx);
            }));
        let cancel = self.cancel_button(cx);
        div()
            .w_full()
            .pl(measure::LABEL + measure::LABEL_GAP)
            .pt(space::S1)
            .child(parted(
                h_flex().gap(space::S2).child(start).child(queue),
                Some(cancel.into_any_element()),
            ))
    }
}
