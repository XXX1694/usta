use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, ClickEvent, Context, DragMoveEvent, Empty, FocusHandle, MouseButton, Pixels, Role,
    Subscription, TestSupportExt, Window, div, relative, transparent_black,
};

use super::Shell;
use super::islands::Lies;
use super::slide::Moving;
use crate::closed::Part;
use crate::cockpit::Half;
use crate::field::Zone;
use crate::ids;
use crate::kept::kept;
use crate::look::Material;
use crate::sidebar::CarriedSession;
use crate::surface::Stretch;
use crate::theme::layout;
use crate::tokens::{beside as token, island, radius, space};

struct Border;

fn spoken(half: Half, is_active: bool) -> &'static str {
    match (half, is_active) {
        (Half::Left, true) => say::columns::first_active(),
        (Half::Left, false) => say::columns::first(),
        (Half::Right, true) => say::columns::second_active(),
        (Half::Right, false) => say::columns::second(),
    }
}

impl Shell {
    pub(super) fn follows_the_keyboard_beside(
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Subscription {
        cx.on_focus_in(focus, window, |this, window, cx| {
            let beside = this.cockpit.read(cx).front_half().other();
            this.turn_to(beside, window, cx);
        })
    }

    pub fn turn_to(&mut self, half: Half, window: &mut Window, cx: &mut Context<Self>) {
        if self.cockpit.read(cx).beside_shown().is_none() {
            return;
        }
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.turn_to(half, cx));
        self.session
            .update(cx, |session, cx| session.focus_composer(window, cx));
    }

    pub(super) fn tells_the_chat(
        &self,
        zones: Vec<Zone>,
        live: bool,
        (moving, lies): (&Moving, Lies),
        wide: Pixels,
        cx: &mut Context<Self>,
    ) -> Stretch {
        let view = self.cockpit.read(cx);
        let is_alone = view.beside_shown().is_none();
        let gap = island::gap(view.fit_widths().window);
        let stretch = match is_alone {
            true => moving.stretch(lies.right.across(), gap),
            false => Stretch::default(),
        };
        self.session.update(cx, |chat, cx| {
            if moving.has_turned() && is_alone {
                chat.is_about_to_be(wide);
            }
            chat.lies_beside(zones, live, cx);
        });
        stretch
    }

    pub(super) fn chats(
        &mut self,
        room: Pixels,
        stretch: Stretch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let view = self.cockpit.read(cx);
        let front = view.front_half();
        let beside = front.other();
        let is_pair = view.beside_shown().is_some();
        let (left, right) = view.halves(room);
        let width = match beside {
            Half::Left => left,
            Half::Right => right,
        };
        let moving = self.halves.follow(is_pair, (beside, width), window, cx);
        let stretch = match moving.is_at_rest() {
            true => stretch,
            false => moving.stretch_of_a_half(),
        };
        let own = match (is_pair, front) {
            (false, _) => room,
            (true, Half::Left) => left,
            (true, Half::Right) => right,
        };
        self.session.update(cx, |chat, cx| {
            if moving.has_turned() {
                chat.is_about_to_be(own);
            }
            chat.stretches(stretch, cx);
        });
        let chat = div().size_full().child(kept(&self.session));
        if !is_pair && moving.is_at_rest() {
            let line = Part::Line.is_open();
            let line = line.then(|| self.session.read(cx).line().clone());
            return chat.relative().children(line).into_any_element();
        }
        let pushed = moving.pushes();
        let chat = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(pushed)
            .right(-pushed)
            .child(chat);
        let page = div().relative().size_full().overflow_hidden();
        if !is_pair {
            return page
                .child(chat)
                .children(moving.leaves_as_sheet(Material::Pane, cx))
                .into_any_element();
        }
        let place = |half: Half| {
            let column = div().absolute().top_0().bottom_0();
            match half {
                Half::Left => column.left_0().w(left),
                Half::Right => column.right_0().w(right),
            }
        };
        let active = place(front)
            .id(ids::CHAT_FRONT)
            .role(Role::Group)
            .aria_label(spoken(front, true))
            .when(moving.is_at_rest(), |front| front.overflow_hidden())
            .child(chat)
            .test_support();
        let quiet = self.one_beside(beside, cx);
        page.id(ids::CHAT_COLUMNS)
            .on_drag_move(cx.listener(Self::drag_the_border))
            .child(active)
            .child(place(beside).child(moving.half(quiet, cx)))
            .when(moving.is_at_rest(), |page| page.child(border(left, cx)))
            .into_any_element()
    }

    fn one_beside(&self, half: Half, cx: &mut Context<Self>) -> AnyElement {
        let cover = div()
            .id(ids::CHAT_COVER)
            .absolute()
            .inset_0()
            .block_mouse_except_scroll()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.turn_to(half, window, cx);
                }),
            )
            .on_drop(cx.listener(Self::dropped))
            .test_support();
        div()
            .id(ids::CHAT_BESIDE)
            .relative()
            .size_full()
            .track_focus(&self.beside_focus)
            .role(Role::Group)
            .aria_label(spoken(half, false))
            .child(kept(&self.beside))
            .child(cover)
            .test_support()
            .into_any_element()
    }

    fn drag_the_border(
        &mut self,
        event: &DragMoveEvent<Border>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let left = event.event.position.x - event.bounds.left();
        let room = event.bounds.size.width;
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.size_the_left(left, room, cx));
    }

    pub(super) fn landing(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let view = self.cockpit.read(cx);
        let takes = cx.has_active_drag() && view.beside_shown().is_none();
        let ring = cx.theme().muted_foreground;
        takes.then(|| {
            div()
                .id(ids::CHAT_LANDING)
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(relative(token::EVEN))
                .p(space::S2)
                .rounded(radius::LG)
                .border_1()
                .border_dashed()
                .border_color(transparent_black())
                .drag_over::<CarriedSession>(move |style, _, _, _| style.border_color(ring))
                .on_drop(cx.listener(|this, carried: &CarriedSession, _, cx| {
                    let id = carried.id;
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.open_beside(id, cx));
                }))
                .test_support()
                .into_any_element()
        })
    }
}

fn border(left: Pixels, cx: &mut Context<Shell>) -> impl IntoElement + use<> {
    let line = div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(token::GRIP / 2.)
        .w(layout::HAIRLINE)
        .bg(cx.theme().border);
    div()
        .id(ids::CHAT_BORDER)
        .absolute()
        .top_0()
        .bottom_0()
        .left(left - token::GRIP / 2.)
        .w(token::GRIP)
        .occlude()
        .cursor_col_resize()
        .child(line)
        .on_drag(Border, |_, _, _, cx| cx.new(|_| Empty))
        .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
            if event.click_count() == 2 {
                this.cockpit
                    .update(cx, |cockpit, cx| cockpit.share_evenly(cx));
            }
        }))
        .test_support()
}
