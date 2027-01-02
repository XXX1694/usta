use ade_devices::live::{Act, Button as Hardware, Side, State};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Hsla, SharedString, TestSupportExt, Window, div, transparent_black,
};

use super::screen::Screen;
use crate::fill;
use crate::ids;
use crate::surface::Card;
use crate::tip;
use crate::tokens::{Type, size, space, width};
use crate::widgets::{dot, row_icon};
use crate::words::Words as _;

struct Said {
    word: SharedString,
    note: Option<SharedString>,
    color: Hsla,
}

fn hardware(button: Hardware) -> (&'static str, &'static str, IconName) {
    match button {
        Hardware::Home => ("home", say::glass::home(), IconName::House),
        Hardware::Lock => ("lock", say::glass::lock(), IconName::Lock),
        Hardware::Back => ("back", say::glass::back(), IconName::ArrowLeft),
        Hardware::Recents => (
            "recents",
            say::glass::recent_apps(),
            IconName::GalleryHorizontalEnd,
        ),
        Hardware::Louder => ("louder", say::glass::volume_up(), IconName::Volume2),
        Hardware::Quieter => ("quieter", say::glass::volume_down(), IconName::Volume1),
    }
}

fn whole_state(word: &SharedString, note: Option<SharedString>) -> SharedString {
    match note {
        Some(note) if note.starts_with(&**word) => note,
        Some(note) => format!("{word}. {note}").into(),
        None => word.clone(),
    }
}

impl Screen {
    fn said(&self, focused: bool, window: &Window, cx: &Context<Self>) -> Said {
        let theme = cx.theme();
        let quiet = |word: SharedString| Said {
            word,
            note: None,
            color: fill::idle(cx),
        };
        match &self.status().state {
            State::Starting(_) => quiet(say::glass::starting().into()),
            State::Closed(_) => quiet(say::glass::closed().into()),
            State::Lost { .. } => Said {
                color: theme.danger,
                ..quiet(say::glass::lost().into())
            },
            State::Live if self.unpainted.is_some() => Said {
                note: self.unpainted.clone(),
                color: theme.danger,
                ..quiet(say::glass::not_drawn().into())
            },
            State::Live if focused && self.status().source.grip.types => Said {
                word: [say::glass::keys_go_here_esc(), say::glass::keys_go_here()]
                    .into_iter()
                    .find(|said| self.has_room_to_say(said, window, cx))
                    .unwrap_or_else(say::glass::keys)
                    .into(),
                note: Some(say::glass::keys_go_here_esc().into()),
                color: theme.ring,
            },
            State::Live if self.status().time_slow().is_some() => Said {
                note: Some(say::glass::its_first_seconds_are().into()),
                ..quiet(say::glass::just_started().into())
            },
            State::Live if self.is_still() => Said {
                note: Some(say::glass::nothing_changes_on_screen().into()),
                ..quiet(say::glass::live().into())
            },
            State::Live => Said {
                color: theme.success,
                ..quiet(say::glass::live().into())
            },
        }
    }

    pub(super) fn bar(&self, focused: bool, window: &Window, cx: &Context<Self>) -> AnyElement {
        let said = self.said(focused, window, cx);
        let is_unsaid = self.is_brief() && self.can_be_touched() && self.unpainted.is_none();
        let muted = cx.theme().muted_foreground;
        let source = &self.status().source;
        let why = source.not_the_best.as_deref();
        let why = why.map(|why| SharedString::from(say::again(why).into_owned()));
        let is_named = self.names_its_source(window, cx);
        let left_out = why
            .clone()
            .filter(|_| !is_named)
            .map(|why| SharedString::from(format!("{}. {why}", say::again(&source.name))));
        let second = why.filter(|_| is_named).map(|why| {
            div()
                .id(ids::live_source(&self.key))
                .flex_none()
                .text_color(fill::idle(cx))
                .child(SharedString::from(say::again(&source.name).into_owned()))
                .tooltip(move |window, cx| tip::words(why.clone()).build(window, cx))
                .test_support()
        });
        let note = said.note.or(left_out);
        let note = match is_unsaid {
            true => Some(whole_state(&said.word, note)),
            false => note,
        };
        let state = h_flex()
            .id(if self.unpainted.is_some() {
                ids::live_unpainted(&self.key)
            } else {
                ids::live_state(&self.key)
            })
            .map(|state| {
                if focused {
                    state.min_w_0()
                } else {
                    state.flex_none()
                }
            })
            .gap(space::S2)
            .child(dot(said.color))
            .when(!is_unsaid, |state| {
                state.child(div().min_w_0().truncate().child(said.word))
            })
            .when_some(note, |state, note| {
                state.tooltip(move |window, cx| tip::words(note.clone()).build(window, cx))
            })
            .test_support();
        let who = h_flex()
            .absolute()
            .inset_0()
            .gap(space::S3)
            .child(state)
            .children(second)
            .child(self.holder(window, cx));
        let who = div()
            .relative()
            .h(size::ROW)
            .flex_auto()
            .max_w_full()
            .child(self.room_of_the_words(is_named))
            .child(who);
        let acts = h_flex()
            .h(size::ROW)
            .flex_none()
            .ml_auto()
            .gap(space::S3)
            .children(self.take_over(cx))
            .children(self.buttons(self.folds_its_buttons(window, cx), cx));
        h_flex()
            .relative()
            .flex_none()
            .w_full()
            .flex_wrap()
            .gap_x(space::S3)
            .bg(cx.theme().background)
            .type_meta()
            .text_color(muted)
            .child(self.measures_its_line(cx))
            .child(who)
            .child(acts)
            .into_any_element()
    }

    fn room_of_the_words(&self, is_named: bool) -> impl IntoElement {
        let source = &self.status().source;
        let second = is_named.then(|| say::again(&source.name).into_owned());
        h_flex()
            .h_0()
            .overflow_hidden()
            .invisible()
            .gap(space::S3)
            .child(
                h_flex()
                    .gap(space::S2)
                    .child(dot(transparent_black()))
                    .children((!self.is_brief()).then(say::glass::live)),
            )
            .children(second.map(SharedString::from))
            .child(self.room_of_the_holder())
    }

    fn buttons(&self, is_folded: bool, cx: &Context<Self>) -> Option<AnyElement> {
        if !self.can_be_touched() {
            return None;
        }
        let grip = &self.status().source.grip;
        if is_folded {
            return self.menu();
        }
        let pushed = grip.buttons.iter().map(|button| {
            let button = *button;
            let (name, label, icon) = hardware(button);
            self.tool(name, label, icon)
                .on_click(cx.listener(move |this, _, _, _| this.push(button)))
        });
        let turned = grip.turns.then(|| {
            self.tool("turn", say::glass::turn(), IconName::RotateCwSquare)
                .on_click(cx.listener(|this, _, _, _| this.turn()))
        });
        let again = self.status().source.better_after_a_restart.then(|| {
            self.tool(
                "again",
                say::glass::try_live_stream_again(),
                IconName::RefreshCw,
            )
            .on_click(cx.listener(|this, _, _, _| this.live().restart()))
        });
        let row = h_flex().flex_none().gap(space::S1);
        let row = row.children(again).children(pushed).children(turned);
        Some(row.into_any_element())
    }

    fn menu(&self) -> Option<AnyElement> {
        let source = &self.status().source;
        let (grip, again) = (source.grip.clone(), source.better_after_a_restart);
        if grip.buttons.is_empty() && !grip.turns && !again {
            return None;
        }
        let (live, hand) = (self.live().clone(), self.live().hand().clone());
        let open = self.tool("more", say::glass::device_buttons(), IconName::Ellipsis);
        let menu = open.dropdown_menu(move |menu, _, _| {
            let acts = grip.buttons.iter().map(|button| {
                let (_, label, _) = hardware(*button);
                (label, Act::Button(*button))
            });
            let turn = grip
                .turns
                .then_some((say::glass::turn(), Act::Turn(Side::Right)));
            let menu = if again {
                let live = live.clone();
                menu.item(
                    PopupMenuItem::new(say::glass::try_live_stream_again())
                        .on_click(move |_, _, _| live.restart()),
                )
            } else {
                menu
            };
            acts.chain(turn).fold(menu, |menu, (label, act)| {
                let hand = hand.clone();
                let item = PopupMenuItem::new(label);
                menu.item(item.on_click(move |_, _, _| hand.send(act.clone())))
            })
        });
        Some(div().flex_none().child(menu).into_any_element())
    }

    fn tool(&self, name: &str, label: &'static str, icon: IconName) -> Button {
        Button::new(ids::live_button(&self.key, name))
            .ghost()
            .icon(row_icon(icon))
            .tooltip(label)
    }

    pub(super) fn notice(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let (title, note, again) = match &self.status().state {
            State::Live => return None,
            State::Starting(step) => return Some(self.starting(step, cx)),
            State::Lost {
                why,
                retrying: true,
            } => (say::glass::picture_is_lost_trying(), why, false),
            State::Lost {
                why,
                retrying: false,
            } => (say::glass::picture_is_lost(), why, true),
            State::Closed(why) => (say::glass::screen_is_closed(), why, false),
        };
        let restart = again.then(|| {
            Button::new(ids::live_restart(&self.key))
                .label(say::glass::restart())
                .offered(cx.theme().foreground, cx)
                .on_click(cx.listener(|this, _, _, _| this.live().restart()))
        });
        let card = v_flex()
            .card(cx)
            .max_w(width::NOTE)
            .items_center()
            .text_center()
            .gap(space::CARD_GAP)
            .child(div().font_medium().child(title))
            .child(
                div()
                    .type_meta()
                    .text_color(cx.theme().muted_foreground)
                    .child(SharedString::from(say::again(note).into_owned())),
            )
            .children(restart);
        Some(centred(card))
    }

    fn starting(&self, step: &str, cx: &Context<Self>) -> AnyElement {
        centred(
            div()
                .min_w_0()
                .max_w(width::NAME)
                .text_center()
                .type_meta()
                .text_color(fill::on_bezel(cx))
                .child(SharedString::from(say::again(step).into_owned())),
        )
    }
}

fn centred(content: impl IntoElement) -> AnyElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p(space::S4)
        .child(content)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hint_names_the_state_that_has_no_room() {
        let whole = |word: &'static str, note: Option<&'static str>| {
            whole_state(&word.into(), note.map(Into::into)).to_string()
        };
        assert_eq!(whole("Live", None), "Live");
        assert_eq!(
            whole("Live", Some("Nothing changes")),
            "Live. Nothing changes"
        );
        let keys = "Keys go here, Esc leaves";
        assert_eq!(whole("Keys", Some(keys)), keys, "a word is not said twice");
    }
}
