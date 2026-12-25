use std::rc::Rc;

use ade_core::{SessionId, time};
use gpui_kit::assets::IconName;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Entity, Pixels, TestSupportExt, Window, div, point, px};

use super::ask::{ANSWER, to_the_chat};
use super::cut::{Cut, Face, cut};
use super::held::Held;
use super::keys::{Keys, Spot};
use super::line::{clock, last_place, line_frame};
use super::wants::Wants;
use super::{Entry, PLACE};
use crate::cockpit::Cockpit;
use crate::fill;
use crate::format::counted;
use crate::signal::{Told, mark, spoken};
use crate::tokens::{Type, home, size, space};
use crate::widgets::{inline_icon, mono};
use crate::words::Words as _;
use crate::{ids, session_menu};

#[derive(Clone)]
pub(super) struct Waiting {
    pub(super) entry: Entry,
    face: Face,
    cut: Rc<Cut>,
}

fn line_of(face: Face) -> Pixels {
    match face {
        Face::Words => size::TITLE_LINE.px(),
        Face::Code => size::CODE_LINE.px(),
    }
}

impl Waiting {
    pub(super) fn of(
        entry: Entry,
        cockpit: &Entity<Cockpit>,
        width: Pixels,
        window: &Window,
        cx: &App,
    ) -> Self {
        let wants = Wants::of(&entry, cockpit.read(cx).state());
        let (text, face) = match wants.command {
            Some(command) => (command, Face::Code),
            None => (wants.title, Face::Words),
        };
        let cut = cut(&text, face, home::WAITS_LINES, width, window, cx);
        Self {
            entry,
            face,
            cut: Rc::new(cut),
        }
    }

    pub(super) fn height(&self) -> Pixels {
        let more = match self.cut.hidden {
            0 => Pixels::ZERO,
            _ => size::TITLE_LINE.px(),
        };
        home::WAITS_PAD * 2. + size::TITLE_LINE + line_of(self.face) * self.cut.lines as f32 + more
    }

    fn told(&self, cockpit: &Entity<Cockpit>, cx: &App) -> Div {
        let text = self.cut.shown.clone();
        let text = match self.face {
            Face::Words => div().type_body().child(text),
            Face::Code => mono(text, cx),
        };
        let more = (self.cut.hidden > 0).then(|| {
            let id = self.entry.session.id;
            h_flex()
                .h(size::TITLE_LINE)
                .gap(space::S2)
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(counted(self.cut.hidden, "more line"))
                .child(
                    to_the_chat(ids::home_answer(id), cockpit, id)
                        .xsmall()
                        .label(ANSWER)
                        .word(cx.theme().foreground, cx)
                        .child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx)))
                        .tab_stop(false),
                )
        });
        v_flex()
            .w_full()
            .child(text.w_full().text_color(fill::soft(cx)))
            .children(more)
    }

    pub(super) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        held: &Entity<Held>,
        keys: &Keys,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let session = &self.entry.session;
        let id = session.id;
        let spot = Spot::Session(id);
        let now = time::now();
        let told = Told::of(session, &self.entry.line, cockpit.read(cx));
        let acts = keys.acts(spot, window, cx);
        let press = opens(id, held, keys, cx);
        let pressed = press.clone();
        let quiet = cx.theme().muted_foreground;
        let place = told
            .place
            .map(|place| div().flex_none().text_color(quiet).child(place));
        let title = h_flex()
            .w_full()
            .h(size::TITLE_LINE)
            .gap(space::S3)
            .type_body()
            .child(div().min_w_0().truncate().font_medium().child(told.title))
            .children(place)
            .child(div().flex_1())
            .child(last_place(
                cockpit,
                (id, PLACE),
                acts,
                clock(session, now, cx),
            ));
        let sign = h_flex()
            .flex_none()
            .w(home::SIGNS)
            .h(size::TITLE_LINE)
            .child(mark(session, self.entry.line.sign, false, PLACE, cx));
        let row = h_flex().id(ids::session_menu(PLACE, id)).size_full();
        let row = keys
            .walkable(row, spot, spoken(session, &self.entry.line), press, cx)
            .cursor_pointer()
            .items_start()
            .py(home::WAITS_PAD)
            .child(sign)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(title)
                    .child(self.told(cockpit, cx)),
            )
            .test_support()
            .map(|row| keys.stop(spot, row, cx))
            .context_menu(session_menu::menu(cockpit, id))
            .occlude(true);
        line_frame(ids::home_card(id), self.height(), keys, spot, window, cx)
            .cursor_pointer()
            .on_click(move |_, window, cx| pressed(window, cx))
            .child(row)
            .test_support()
            .into_any_element()
    }
}

fn opens(
    id: SessionId,
    held: &Entity<Held>,
    keys: &Keys,
    cx: &App,
) -> impl Fn(&mut Window, &mut App) + Clone + 'static {
    let (held, scroll) = (held.clone(), keys.scroll(cx));
    move |_, cx| {
        scroll.set_offset(point(px(0.), px(0.)));
        held.update(cx, |held, cx| {
            held.chosen = Some(id);
            cx.notify();
        });
    }
}
