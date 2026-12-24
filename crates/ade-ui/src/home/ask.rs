use ade_core::{SessionId, time};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Entity, SharedString, TestSupportExt, Window, canvas, div};

use super::choice::Options;
use super::held::Held;
use super::keys::{Keys, Spot};
use super::turn::{coming, words};
use super::wants::Wants;
use super::{Entry, PLACE};
use crate::cockpit::Cockpit;
use crate::fill;
use crate::format::counted;
use crate::motion::now;
use crate::signal::{Told, mark, spoken};
use crate::tokens::{Type, home, leaf, radius, size, space};
use crate::widgets::{inline_icon, mono};
use crate::words::Words as _;
use crate::{ids, session_menu};

const ANSWER: &str = "Answer";
const OPEN: &str = "Open";
const NEXT: &str = "Next question";

pub(super) struct Ask {
    held: Entity<Held>,
    asked: Option<(Entry, Wants)>,
    at: usize,
    waits: Vec<SessionId>,
}

impl Ask {
    pub(super) fn of(
        cockpit: &Entity<Cockpit>,
        waiting: &[Entry],
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let held = window.use_keyed_state(ids::HOME_ASK, cx, |_, _| Held::default());
        let waits: Vec<SessionId> = waiting.iter().map(|entry| entry.session.id).collect();
        let chosen = held.read(cx).chosen;
        let at = waits
            .iter()
            .position(|id| Some(*id) == chosen)
            .unwrap_or_default();
        let answered = held.read(cx).just_answered(now(cx));
        if answered.is_some() {
            window.request_animation_frame();
        }
        let asked = answered.or_else(|| {
            let entry = waiting.get(at)?.clone();
            let state = cockpit.read(cx).state();
            let wants = Wants::of(&entry.session, state, time::now());
            Some((entry, wants))
        });
        let (shown, now) = (asked.clone(), now(cx));
        held.update(cx, |held, _| held.show(shown, now));
        Self {
            held,
            asked,
            at,
            waits,
        }
    }

    pub(super) fn session(&self) -> Option<SessionId> {
        self.asked.as_ref().map(|(entry, _)| entry.session.id)
    }

    pub(super) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        keys: &Keys,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let (at, moves) = (now(cx), !cx.reduce_motion());
        let held = self.held.read(cx);
        let (since, room) = (held.since, held.room(at).filter(|_| moves));
        if room.is_some() {
            window.request_animation_frame();
        }
        let body = self.asked.as_ref().map(|asked| {
            let whole = self.whole(cockpit, asked, keys, window, cx);
            coming(words(since, window, cx)).child(whole)
        });
        if body.is_none() && room.is_none() {
            return None;
        }
        let lane = home::SIGNS + space::S2;
        let inside = div()
            .relative()
            .flex_none()
            .w_full()
            .pl(lane)
            .pr(space::S2)
            .pt(home::OVER_THE_QUESTION)
            .child(self.measured())
            .children(body);
        let frame = div()
            .flex_none()
            .ml(-lane)
            .mr(-space::S2)
            .when_some(room, |frame, room| frame.h(room).overflow_hidden())
            .child(inside);
        Some(frame.into_any_element())
    }

    fn measured(&self) -> impl IntoElement + use<> {
        let held = self.held.clone();
        canvas(
            move |bounds, window, cx| {
                let height = bounds.size.height;
                let moves = held.update(cx, |held, _| held.measured(height));
                if moves {
                    window.defer(cx, |window, _| window.refresh());
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    fn whole(
        &self,
        cockpit: &Entity<Cockpit>,
        (entry, wants): &(Entry, Wants),
        keys: &Keys,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let question = div()
            .w_full()
            .max_w(home::QUESTION)
            .pt(space::S2)
            .type_question()
            .child(SharedString::from(wants.title.clone()));
        let command = wants.command.as_deref().map(|text| command(text, cx));
        let answers = match &wants.choice {
            Some(choice) => {
                let options = Options {
                    held: &self.held,
                    cockpit,
                    session: entry.session.id,
                    choice,
                };
                options.drawn(window, cx)
            }
            None => way_in(cockpit, entry, cx),
        };
        v_flex()
            .w_full()
            .child(self.head(cockpit, entry, keys, cx))
            .child(question)
            .children(command)
            .child(answers)
    }

    fn head(&self, cockpit: &Entity<Cockpit>, entry: &Entry, keys: &Keys, cx: &App) -> Div {
        let session = &entry.session;
        let id = session.id;
        let told = Told::of(session, cockpit.read(cx).state(), time::now());
        let spot = Spot::Session(id);
        let entered = cockpit.clone();
        let press = move |_: &mut Window, cx: &mut App| {
            entered.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
        };
        let quiet = cx.theme().muted_foreground;
        let place = told.place.map(|place| {
            div()
                .flex_none()
                .max_w_1_2()
                .truncate()
                .text_color(quiet)
                .child(place)
        });
        let who = h_flex().id(ids::session_menu(PLACE, id));
        let who = keys
            .walkable(who, spot, spoken(session), press, cx)
            .cursor_pointer()
            .min_w_0()
            .max_w_full()
            .gap(space::S3)
            .type_body()
            .child(div().min_w_0().truncate().font_medium().child(told.title))
            .children(place)
            .test_support()
            .map(|who| keys.stop(spot, who, cx))
            .context_menu(session_menu::menu(cockpit, id))
            .occlude(true);
        let sign = h_flex()
            .absolute()
            .left(-home::SIGNS)
            .h_full()
            .child(mark(session, false, false, PLACE, cx));
        h_flex()
            .relative()
            .w_full()
            .h(size::HEADLINE)
            .gap(space::S3)
            .child(sign)
            .child(div().flex_1().min_w_0().flex().child(who))
            .children(self.which(cx))
    }

    fn which(&self, cx: &App) -> Option<Button> {
        let count = self.waits.len();
        let next = *self.waits.get((self.at + 1) % count.max(1))?;
        if count < 2 {
            return None;
        }
        let held = self.held.clone();
        let button = Button::new(ids::HOME_ASK_NEXT)
            .label(format!("{} of {count}", self.at + 1))
            .word(cx.theme().muted_foreground, cx)
            .child(inline_icon(IconName::ChevronRight).text_color(fill::idle(cx)))
            .accessibility_label(NEXT)
            .mr(-space::S2)
            .on_click(move |_, _, cx| {
                held.update(cx, |held, cx| {
                    held.chosen = Some(next);
                    cx.notify();
                });
            });
        Some(button)
    }
}

fn cut(text: &str) -> (String, usize) {
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() <= home::COMMAND_LINES {
        return (text.to_owned(), 0);
    }
    let shown = &lines[..home::COMMAND_LINES - 1];
    (
        shown.join("\n").trim_end().to_owned(),
        lines.len() - shown.len(),
    )
}

fn command(text: &str, cx: &App) -> Div {
    let (shown, more) = cut(text);
    let more = (more > 0).then(|| {
        div()
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child(counted(more, "more line"))
    });
    v_flex()
        .w_full()
        .max_w(home::ASKED)
        .mt(space::S4)
        .px(space::S4)
        .py(space::S3)
        .gap(space::S1)
        .rounded(radius::LG)
        .bg(fill::card(cx))
        .child(
            mono(shown, cx)
                .w_full()
                .text_ellipsis()
                .line_clamp(home::COMMAND_LINES),
        )
        .children(more)
}

fn way_in(cockpit: &Entity<Cockpit>, entry: &Entry, cx: &App) -> Div {
    let id = entry.session.id;
    let opened = cockpit.clone();
    let button = Button::new(ids::home_answer(id))
        .label(match entry.waits_for_an_answer() {
            true => ANSWER,
            false => OPEN,
        })
        .offered(cx.theme().foreground, cx)
        .min_w(leaf::ACTION)
        .on_click(move |_, _, cx| {
            opened.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
        });
    h_flex().pt(space::S4).child(button)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_command_says_how_much_of_it_is_not_shown() {
        assert_eq!(cut("npm test"), ("npm test".to_owned(), 0));
        assert_eq!(cut("a\nb\nc\nd"), ("a\nb\nc\nd".to_owned(), 0));
        assert_eq!(cut("a\nb\n\nd\ne"), ("a\nb".to_owned(), 2));
    }
}
