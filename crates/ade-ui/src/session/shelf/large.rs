use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

use ade_core::enclosed;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, FocusHandle, KeyDownEvent, ObjectFit, Role, SharedString, Task, TestSupportExt,
    Window, div, img,
};

use super::tile::note_of;
use crate::carried::{self, Seen};
use crate::editor::page::known;
use crate::ids;
use crate::motion;
use crate::tokens::{Type, motion as timing, radius, shelf, size, space};
use crate::widgets::quiet;
use crate::words::Words as _;

pub(super) fn open(files: &[PathBuf], at: &Path, window: &mut Window, cx: &mut App) {
    let at_a_place = at.to_str().map(enclosed::parted);
    if let Some((file, Some((line, _)))) = at_a_place {
        return known::shows_a_line(Path::new(file), line, cx);
    }
    if !carried::is_a_picture(at) {
        cx.reveal_path(at);
        return;
    }
    if window.has_active_dialog(cx) {
        return;
    }
    let pictures: Vec<PathBuf> = files
        .iter()
        .filter(|file| carried::is_a_picture(file))
        .cloned()
        .collect();
    let at = pictures.iter().position(|file| file == at).unwrap_or(0);
    let view = cx.new(|cx| Large::new(pictures, at, cx));
    let focus = view.read(cx).focus.clone();
    window.open_dialog(cx, move |dialog, window, cx| {
        let room = window.viewport_size();
        let edge = shelf::LARGE_EDGE;
        dialog
            .w(room.width - edge * 2.)
            .margin_top(edge)
            .rounded(radius::LG)
            .bg(cx.theme().background)
            .close_button(false)
            .p_0()
            .child(
                div()
                    .w_full()
                    .h(room.height - edge * 2.)
                    .child(view.clone()),
            )
    });
    focus.focus(window, cx);
}

enum Sight {
    Looking(#[expect(dead_code, reason = "dropping it stops the look")] Task<()>),
    Here(Rc<Seen>, Instant),
    Gone,
}

struct Large {
    pictures: Vec<PathBuf>,
    at: usize,
    sight: Sight,
    focus: FocusHandle,
}

impl Large {
    fn new(pictures: Vec<PathBuf>, at: usize, cx: &mut Context<Self>) -> Self {
        cx.on_release(|large, cx| large.let_go(cx)).detach();
        let mut large = Self {
            pictures,
            at,
            sight: Sight::Gone,
            focus: cx.focus_handle(),
        };
        large.look(cx);
        large
    }

    fn let_go(&mut self, cx: &mut App) {
        if let Sight::Here(seen, _) = std::mem::replace(&mut self.sight, Sight::Gone)
            && let Some(still) = &seen.still
        {
            cx.drop_image(still.clone(), None);
        }
    }

    fn look(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.pictures.get(self.at).cloned() else {
            return;
        };
        self.let_go(cx);
        let seen = cx.background_spawn(async move { carried::look(&path, shelf::WHOLE) });
        self.sight = Sight::Looking(cx.spawn(async move |this, cx| {
            let seen = seen.await;
            this.update(cx, |large, cx| {
                large.sight = match seen {
                    Some(seen) => Sight::Here(Rc::new(seen), motion::now(cx)),
                    None => Sight::Gone,
                };
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let next = self.at.checked_add_signed(by);
        if let Some(next) = next.filter(|next| *next < self.pictures.len()) {
            self.at = next;
            self.look(cx);
        }
    }

    fn key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        match event.keystroke.key.as_str() {
            "left" | "up" => self.step(-1, cx),
            "right" | "down" => self.step(1, cx),
            _ => return false,
        }
        true
    }

    fn head(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let quiet = theme.muted_foreground;
        let path = self.pictures.get(self.at).cloned().unwrap_or_default();
        let name = enclosed::file_name(&path.to_string_lossy()).to_owned();
        let note = match &self.sight {
            Sight::Here(seen, _) => note_of(&path, seen),
            _ => String::new(),
        };
        let many = self.pictures.len();
        let steps = (many > 1).then(|| {
            let step = |id: &'static str, icon, hint: &'static str, by: isize, is_last: bool| {
                Button::new(id)
                    .icon(icon)
                    .word(if is_last { crate::fill::off(cx) } else { quiet }, cx)
                    .tooltip(hint)
                    .on_click(cx.listener(move |large, _, _, cx| large.step(by, cx)))
            };
            h_flex()
                .flex_none()
                .child(step(
                    ids::SHOWN_LARGE_BACK,
                    IconName::ChevronLeft,
                    say::session::previous(),
                    -1,
                    self.at == 0,
                ))
                .child(
                    div()
                        .type_note()
                        .text_color(quiet)
                        .child(SharedString::from(say::session::one_of_many(
                            self.at + 1,
                            many,
                        ))),
                )
                .child(step(
                    ids::SHOWN_LARGE_ON,
                    IconName::ChevronRight,
                    say::session::next(),
                    1,
                    self.at + 1 == many,
                ))
        });
        h_flex()
            .flex_none()
            .h(size::SUBBAR)
            .pl(space::S5)
            .pr(space::S3)
            .gap(space::S2)
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(space::S3)
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .type_running_head()
                            .child(SharedString::from(name)),
                    )
                    .child(
                        div()
                            .flex_none()
                            .type_meta()
                            .text_color(quiet)
                            .child(SharedString::from(note)),
                    ),
            )
            .children(steps)
            .child(
                Button::new(ids::SHOWN_LARGE_REVEAL)
                    .icon(IconName::FolderOpen)
                    .word(quiet, cx)
                    .tooltip(say::common::show_in_finder())
                    .on_click(move |_, _, cx| cx.reveal_path(&path)),
            )
            .child(
                Button::new(ids::SHOWN_LARGE_CLOSE)
                    .icon(IconName::X)
                    .word(quiet, cx)
                    .tooltip(say::common::close())
                    .on_click(|_, window, cx| window.close_dialog(cx)),
            )
    }
}

impl Render for Large {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let spoken = self
            .pictures
            .get(self.at)
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default();
        let picture = match &self.sight {
            Sight::Here(seen, since) => match &seen.still {
                Some(still) => img(still.clone())
                    .size_full()
                    .object_fit(ObjectFit::ScaleDown)
                    .opacity(motion::progress(
                        true,
                        Some(*since),
                        timing::DEVELOP,
                        window,
                        cx,
                    ))
                    .into_any_element(),
                None => quiet(say::session::this_picture_cannot_be(), cx).into_any_element(),
            },
            Sight::Looking(_) => div().into_any_element(),
            Sight::Gone => quiet(say::session::this_picture_cannot_be(), cx).into_any_element(),
        };
        v_flex()
            .id(ids::SHOWN_LARGE)
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|large, event, _, cx| {
                if large.key(event, cx) {
                    cx.stop_propagation();
                }
            }))
            .child(self.head(cx))
            .child(
                div()
                    .id(ids::SHOWN_LARGE_PICTURE)
                    .flex_1()
                    .min_h_0()
                    .p(space::S5)
                    .pt(space::S1)
                    .role(Role::Image)
                    .aria_label(spoken)
                    .child(picture)
                    .test_support(),
            )
            .test_support()
    }
}
