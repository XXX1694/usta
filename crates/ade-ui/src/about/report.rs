use ade_core::veil::{for_others, without_keys};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::dialog::DialogEntrance;
use gpui_kit::component::input::{InputEvent, TextareaState};
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClipboardItem, Context, Div, Entity, Focusable as _, Role, ScrollHandle,
    SharedString, Subscription, TestSupportExt, Window, div,
};

use super::details::Group;
use super::draft::{Draft, KINDS, Kind, Went};
use super::form::{ISSUES, filled};
use crate::folio::lines;
use crate::motion::{Reveal, Toggles, entering};
use crate::segmented::{Segment, segmented};
use crate::text_size::within;
use crate::theme::layout;
use crate::toasts::{self, Toast};
use crate::tokens::{Type, motion, press, radius, size, space};
use crate::words::Words as _;
use crate::{fill, ids, page};

const COPIED_KEY: &str = "about-copied";
const RULE: &str = "\n\n---\n";
const MOST_LINES: usize = 8;

pub(super) struct Report {
    words: Entity<TextareaState>,
    draft: Draft,
    groups: Option<Vec<Group>>,
    folds: Toggles<&'static str>,
    scroll: ScrollHandle,
    went: Option<Went>,
    _heard: Subscription,
}

pub(super) fn show(window: &mut Window, cx: &mut App) -> Entity<Report> {
    let view = cx.new(|cx| Report::new(window, cx));
    let shown = view.clone();
    window.open_dialog(cx, move |dialog, window, cx| {
        dialog
            .entrance(DialogEntrance::Fade)
            .rounded(radius::LG)
            .bg(cx.theme().popover)
            .px(space::S6)
            .py(space::S5)
            .w(within(layout::DIALOG_WIDTH, window))
            .close_button(false)
            .on_ok(|_, _, _| false)
            .child(shown.clone())
    });
    let words = view.read(cx).words.focus_handle(cx);
    words.focus(window, cx);
    view
}

impl Report {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let kept = std::mem::take(cx.default_global::<Draft>());
        let draft = match kept.is_posted {
            true => Draft::default(),
            false => kept,
        };
        *cx.default_global::<Draft>() = draft.clone();
        let words = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, MOST_LINES)
                .placeholder(draft.kind.asks())
                .default_value(draft.words.clone())
        });
        let heard = cx.subscribe(&words, |report, words, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                report.draft.words = words.read(cx).value().to_string();
                report.went = None;
                report.draft.is_posted = false;
                report.keeps(cx);
            }
        });
        Self {
            words,
            draft,
            groups: None,
            folds: Toggles::default(),
            scroll: ScrollHandle::new(),
            went: None,
            _heard: heard,
        }
    }

    pub(super) fn has_read(&mut self, groups: Vec<Group>, cx: &mut Context<Self>) {
        self.groups = Some(groups);
        cx.notify();
    }

    fn keeps(&self, cx: &mut Context<Self>) {
        *cx.default_global::<Draft>() = self.draft.clone();
        cx.notify();
    }

    fn turn_to(&mut self, kind: Kind, window: &mut Window, cx: &mut Context<Self>) {
        self.draft.kind = kind;
        self.went = None;
        self.words.update(cx, |words, cx| {
            words.set_placeholder(kind.asks(), window, cx);
        });
        self.keeps(cx);
    }

    fn goes(&self, group: &Group) -> bool {
        !group.can_go || (self.draft.kind == Kind::Problem && !self.draft.gone.contains(group.name))
    }

    fn drop_group(&mut self, name: &'static str, cx: &mut Context<Self>) {
        self.draft.gone.insert(name);
        self.folds.turn(name, false, cx);
        self.went = None;
        self.keeps(cx);
    }

    fn put_back(&mut self, cx: &mut Context<Self>) {
        for name in std::mem::take(&mut self.draft.gone) {
            self.folds.turn(name, true, cx);
        }
        self.went = None;
        self.keeps(cx);
    }

    fn own_words(&self) -> String {
        for_others(self.draft.words.trim())
    }

    fn is_too_long(&self) -> bool {
        self.groups.is_some() && self.form().is_none()
    }

    fn form(&self) -> Option<String> {
        filled(&self.own_words(), &self.whole()?)
    }

    fn whole(&self) -> Option<String> {
        let groups = self
            .groups
            .as_ref()?
            .iter()
            .filter(|group| self.goes(group));
        let told: Vec<&str> = groups.map(|group| group.told.as_str()).collect();
        let (own, told) = (self.own_words(), told.join("\n"));
        Some(match own.is_empty() {
            true => told,
            false => format!("{own}{RULE}{told}"),
        })
    }

    fn opens(&mut self, cx: &mut Context<Self>) {
        let Some(whole) = self.whole() else {
            return;
        };
        let form = self.form();
        self.went = Some(match form {
            Some(_) => Went::Filled,
            None => Went::Copied,
        });
        self.draft.is_posted = true;
        self.keeps(cx);
        if form.is_none() {
            cx.write_to_clipboard(ClipboardItem::new_string(whole));
        }
        cx.open_url(form.as_deref().unwrap_or(ISSUES));
    }

    fn copies(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(whole) = self.whole() else {
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(whole));
        let told = Toast::info(say::about::details_copied()).key(COPIED_KEY);
        toasts::push(told.stays(motion::LONG_LOOK), window, cx);
    }

    fn kinds(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let selected = usize::from(self.draft.kind == Kind::Idea);
        let report = cx.weak_entity();
        segmented(
            ids::REPORT_KIND,
            KINDS.map(|kind| Segment::new(kind.word())),
            selected,
            move |at: &usize, window, cx| {
                let kind = KINDS.get(*at).copied().unwrap_or_default();
                report
                    .update(cx, |report, cx| report.turn_to(kind, window, cx))
                    .ok();
            },
            cx,
        )
    }

    fn group(&self, group: &Group, window: &Window, cx: &Context<Self>) -> Option<AnyElement> {
        let (name, goes) = (group.name, self.goes(group));
        let since = self.folds.since(name);
        let reveal = Reveal::new(&ids::report_group(name), goes, since, window, cx);
        if !reveal.shown() {
            return None;
        }
        let close = group.can_go.then(|| {
            Button::new(ids::report_drop(name))
                .icon(IconName::X)
                .word(cx.theme().muted_foreground, cx)
                .accessibility_label(say::about::leave_out(group.told.clone()))
                .on_click(cx.listener(move |report, _, _, cx| report.drop_group(name, cx)))
        });
        let line = h_flex()
            .w_full()
            .items_start()
            .gap(space::S2)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(SharedString::from(group.told.clone())),
            )
            .children(close.map(|close| h_flex().flex_none().h(size::CODE_LINE).child(close)));
        Some(reveal.wrap(line))
    }

    fn block(&self, window: &Window, cx: &Context<Self>) -> Div {
        let room = window.viewport_size().height - size::AROUND_TOLD.px();
        let tall = room.max(size::ASKED_LEAST.px()).min(size::ASKED.px());
        let inset = |body: AnyElement| {
            div()
                .id(ids::REPORT_TOLD)
                .role(Role::Group)
                .aria_label(self.whole().unwrap_or_default())
                .w_full()
                .max_h(tall)
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .rounded(radius::MD)
                .bg(fill::inset(cx))
                .px(space::S3)
                .py(space::S2)
                .font_family(cx.theme().mono_font_family.clone())
                .type_code()
                .child(body)
                .test_support()
        };
        let body = match &self.groups {
            None => div().child(say::about::collecting()).into_any_element(),
            Some(groups) => {
                let shown = groups.iter().filter_map(|it| self.group(it, window, cx));
                v_flex()
                    .w_full()
                    .gap(space::S2)
                    .children(shown)
                    .into_any_element()
            }
        };
        let goes_on = page::cut_where_it_goes_on(ids::REPORT_GOES_ON, &self.scroll, space::S2, cx);
        let has_gaps = self.draft.kind == Kind::Problem && !self.draft.gone.is_empty();
        let back = has_gaps.then(|| {
            Button::new(ids::REPORT_PUT_BACK)
                .label(say::about::put_back())
                .word(cx.theme().muted_foreground, cx)
                .mr(-press::PAD)
                .on_click(cx.listener(|report, _, _, cx| report.put_back(cx)))
        });
        v_flex()
            .w_full()
            .gap(space::S1)
            .child(
                h_flex()
                    .w_full()
                    .h(size::ROW_SM)
                    .justify_between()
                    .child(page::hint(say::about::goes_with_it(), cx))
                    .children(back),
            )
            .child(div().relative().w_full().child(inset(body)).child(goes_on))
            .child(page::hint(say::about::never_in_it_paths(), cx))
    }

    fn acts(&self, cx: &Context<Self>) -> Div {
        let is_ready = self.groups.is_some();
        let quiet = cx.theme().muted_foreground;
        let posts = Button::new(ids::REPORT_OPEN)
            .label(match self.is_too_long() {
                true => say::about::copy_and_open_github(),
                false => say::about::open_github(),
            })
            .commit(!is_ready, cx)
            .on_click(cx.listener(|report, _, _, cx| report.opens(cx)));
        let copies = Button::new(ids::REPORT_COPY)
            .label(say::about::copy())
            .word(cx.theme().foreground, cx)
            .on_click(cx.listener(|report, _, window, cx| report.copies(window, cx)));
        let leaves = Button::new(ids::REPORT_CANCEL)
            .label(match self.went {
                Some(_) => say::common::close(),
                None => say::common::cancel(),
            })
            .word(quiet, cx)
            .on_click(|_, window, cx| window.close_dialog(cx));
        h_flex()
            .w_full()
            .flex_wrap()
            .gap(space::S2)
            .child(posts)
            .child(copies)
            .child(leaves)
    }

    fn before(&self, cx: &Context<Self>) -> Option<Div> {
        let told = match self.is_too_long() {
            true => say::about::too_long_to_fill_in(),
            false => say::about::sends_nothing(),
        };
        self.went.is_none().then(|| page::hint(told, cx))
    }

    fn after(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let went = self.went?;
        let told = v_flex()
            .id(ids::REPORT_COPIED)
            .role(Role::Status)
            .aria_label(went.told())
            .child(page::hint(went.told(), cx))
            .child(page::hint(say::about::open_it_yourself(ISSUES), cx))
            .test_support();
        Some(entering(told, ids::REPORT_COPIED.into(), cx))
    }
}

impl Render for Report {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let own = &self.draft.words;
        let is_a_key = without_keys(own) != *own;
        let warned = is_a_key.then(|| {
            page::hint(say::about::looks_like_a_key(), cx)
                .id(ids::REPORT_KEY)
                .text_color(cx.theme().foreground)
                .test_support()
        });
        let words = v_flex()
            .w_full()
            .gap(space::S1)
            .child(lines(
                ids::REPORT_WORDS,
                &self.words,
                self.draft.kind.asks(),
            ))
            .child(page::hint(say::about::own_words_go_without_keys(), cx))
            .children(warned);
        v_flex()
            .id(ids::REPORT)
            .w_full()
            .gap(space::S4)
            .child(self.kinds(cx))
            .child(words)
            .child(self.block(window, cx))
            .children(self.before(cx))
            .child(self.acts(cx))
            .children(self.after(cx))
            .test_support()
    }
}
