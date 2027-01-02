use ade_core::SessionId;
use ade_git::FileDiff;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::dialog::DialogEntrance;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, SharedString, Task, TestSupportExt, Window, div};

use crate::cockpit::Cockpit;
use crate::commits::changed;
use crate::ids;
use crate::text_size::within;
use crate::theme::layout;
use crate::tokens::{Type, press, radius, space};
use crate::words::Words as _;

const MOST_FILES: usize = 40;

struct Edits {
    title: SharedString,
    files: Option<Result<Vec<FileDiff>, ()>>,
    _reads: Task<()>,
}

pub(super) fn open(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    trees: (String, String),
    title: String,
    window: &mut Window,
    cx: &mut App,
) {
    if window.has_active_dialog(cx) {
        return;
    }
    let read = cockpit.update(cx, |cockpit, cx| cockpit.edits_between(session, trees, cx));
    let view = cx.new(|cx: &mut Context<Edits>| Edits {
        title: title.into(),
        files: None,
        _reads: cx.spawn(async move |this, cx| {
            let files = read.await;
            this.update(cx, |this, cx| {
                this.files = Some(files.map_err(|error| {
                    tracing::warn!(kind = %error.in_short(), "the edits of a turn were not read");
                }));
                cx.notify();
            })
            .ok();
        }),
    });
    window.open_dialog(cx, move |dialog, window, cx| {
        let close = Button::new(ids::BROKE_DIFF_CLOSE)
            .label(say::common::close())
            .word(cx.theme().foreground, cx)
            .ml(-press::PAD)
            .on_click(|_, window, cx| window.close_dialog(cx));
        dialog
            .entrance(DialogEntrance::Fade)
            .rounded(radius::LG)
            .bg(cx.theme().popover)
            .px(space::S6)
            .py(space::S5)
            .w(within(layout::EDITS_WIDTH, window))
            .close_button(false)
            .child(view.clone())
            .footer(h_flex().child(close))
    });
}

impl Render for Edits {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let told = |words: &'static str| div().type_body().text_color(quiet).child(words);
        let most = (window.viewport_size().height - layout::BROKE_AROUND_THE_LIST.px())
            .min(layout::EDITS_HEIGHT.px());
        let body = match &self.files {
            None => div().into_any_element(),
            Some(Err(())) => told(say::broke::edits_not_read()).into_any_element(),
            Some(Ok(files)) => v_flex()
                .id(ids::BROKE_DIFF_LIST)
                .w_full()
                .max_h(most)
                .overflow_y_scroll()
                .children(files.iter().take(MOST_FILES).map(|file| changed(file, cx)))
                .children(
                    files
                        .len()
                        .checked_sub(MOST_FILES)
                        .filter(|left| *left > 0)
                        .map(|left| {
                            div()
                                .p(space::S3)
                                .child(say::commits::files_not_shown(left))
                        }),
                )
                .test_support()
                .into_any_element(),
        };
        v_flex()
            .id(ids::BROKE_DIFF)
            .w_full()
            .gap(space::S4)
            .child(div().type_title().truncate().child(self.title.clone()))
            .child(body)
            .test_support()
    }
}
