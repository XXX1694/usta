use std::rc::Rc;

use ade_core::{SessionId, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, Sizable as _, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Entity, Pixels, SharedString, TestSupportExt, Window, div, point, px,
};

use super::ask::to_the_chat;
use super::cut::{Cut, Face, cut};
use super::held::Held;
use super::keys::{Keys, Spot};
use super::line::{clock, last_place, line_frame};
use super::wants::Wants;
use super::{Entry, PLACE};
use crate::cockpit::Cockpit;
use crate::fill;
use crate::signal::{Told, mark, spoken};
use crate::tokens::{Type, home, press, size, space};
use crate::widgets::{inline_icon, mono};
use crate::words::Words as _;
use crate::{ids, session_menu};

#[derive(Clone)]
pub(super) struct Waiting {
    pub(super) entry: Entry,
    wish: Option<SharedString>,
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
        let (wish, text, face) = match wants.command {
            Some(command) => (Some(wants.title.into()), command, Face::Code),
            None => (None, wants.title, Face::Words),
        };
        let cut = cut(&text, face, home::WAITS_LINES, width, window, cx);
        Self {
            entry,
            wish,
            face,
            cut: Rc::new(cut),
        }
    }

    pub(super) fn height(&self) -> Pixels {
        let wish = match self.wish {
            Some(_) => size::TITLE_LINE.px(),
            None => Pixels::ZERO,
        };
        let text = line_of(self.face) * self.cut.lines as f32;
        home::WAITS_PAD * 2. + size::TITLE_LINE * 2. + wish + text
    }

    fn way(&self, cockpit: &Entity<Cockpit>, cx: &App) -> Div {
        let id = self.entry.session.id;
        let more = self.cut.hidden;
        let more = (more > 0).then(|| say::home::more_lines(more));
        let answer = to_the_chat(ids::home_answer(id), cockpit, id)
            .xsmall()
            .label(self.entry.way())
            .word(cx.theme().foreground, cx)
            .child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx)))
            .tab_stop(false);
        h_flex()
            .h(size::TITLE_LINE)
            .gap(space::S2)
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .when(more.is_none(), |way| way.ml(-press::PAD_XS))
            .children(more)
            .child(answer)
    }

    fn told(&self, cockpit: &Entity<Cockpit>, cx: &App) -> Div {
        let theme = cx.theme();
        let text = self.cut.shown.clone();
        let text = match self.face {
            Face::Words => div().type_body().text_color(theme.foreground).child(text),
            Face::Code => mono(text, cx).text_color(theme.muted_foreground),
        };
        let wish = self.wish.clone().map(|wish| {
            div()
                .h(size::TITLE_LINE)
                .truncate()
                .type_body()
                .text_color(theme.foreground)
                .child(wish)
        });
        v_flex()
            .w_full()
            .children(wish)
            .child(text.w_full())
            .child(self.way(cockpit, cx))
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
