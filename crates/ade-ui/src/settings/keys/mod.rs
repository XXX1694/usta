mod row;

use ade_core::OwnKeys;
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, Entity, KeyDownEvent, Keystroke, KeystrokeEvent, ScrollHandle, Subscription,
    TestSupportExt, Window, div,
};

use super::chapters::Chapter;
use super::isle::Isle;
use super::line::Sought;
use crate::focus::Walk;
use crate::folio::{blank, measure};
use crate::shortcuts::{self, Command, Layout, Refusal, shown};
use crate::toasts::{self, Toast};
use crate::tokens::{Type, press, space, waits};
use crate::words::Words as _;
use crate::{ids, prefs, tongue};

const STOPS: &str = "escape";
const EMPTIES: &str = "backspace";
const TAKES: &str = "enter";
const LEAVES: &str = "tab";
const ARE_BACK: &str = "usual-keys";

#[derive(Clone, Debug, PartialEq)]
enum Asked {
    Nothing,
    ForKeys,
    Refused(Keystroke, Refusal),
    ToMove(Keystroke, &'static str),
}

pub struct KeysList {
    search: Entity<InputState>,
    walk: Walk<&'static str>,
    scroll: ScrollHandle,
    records: Option<&'static str>,
    asked: Asked,
    lost: Option<(&'static str, usize)>,
    narrowed: String,
    _subscriptions: Vec<Subscription>,
}

fn plain(text: &str) -> String {
    let kept = text.chars().filter(|sign| !" +-".contains(*sign));
    kept.flat_map(char::to_lowercase).collect()
}

fn fits(command: &Command, layout: &Layout, wanted: &str) -> bool {
    let named = [command.label].into_iter().chain(command.other_names());
    let key = layout.first_key(command.name());
    let key = key.map(|key| [shown(key), layout.spelled(key)]);
    let mut said = named
        .map(plain)
        .chain(key.into_iter().flatten().map(|key| plain(&key)));
    said.any(|said| said.contains(wanted))
}

fn listed(layout: &Layout, wanted: &str) -> Vec<Command> {
    let wanted = plain(wanted);
    let all = [shortcuts::the_palette()]
        .into_iter()
        .chain(shortcuts::commands());
    all.filter(|command| fits(command, layout, &wanted))
        .collect()
}

impl KeysList {
    fn is_narrowed(&mut self, wanted: String, cx: &mut Context<Self>) {
        if self.narrowed != wanted {
            self.narrowed = wanted;
            self.rest(cx);
        }
    }

    fn both(&self, layout: &Layout, wanted: &str) -> Vec<Command> {
        let narrowed = plain(&self.narrowed);
        let mut found = listed(layout, wanted);
        found.retain(|command| fits(command, layout, &narrowed));
        found
    }

    pub fn new(scroll: ScrollHandle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = tongue::field(say::keys::search, window, cx);
        let walk = Walk::new(cx);
        let here = window.window_handle();
        let list = cx.weak_entity();
        let subscriptions = vec![
            cx.subscribe(&search, |list, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    list.rest(cx);
                }
            }),
            cx.on_focus_out(walk.focus(), window, |list, _, _, cx| {
                if !matches!(list.asked, Asked::ToMove(..)) {
                    list.rest(cx);
                }
            }),
            cx.intercept_keystrokes(move |event, window, cx| {
                if window.window_handle() != here {
                    return;
                }
                let heard = list.update(cx, |list, cx| list.hears(event, window, cx));
                if heard.unwrap_or_default() {
                    cx.stop_propagation();
                }
            }),
        ];
        Self {
            search,
            walk,
            scroll,
            records: None,
            asked: Asked::Nothing,
            lost: None,
            narrowed: String::new(),
            _subscriptions: subscriptions,
        }
    }

    fn rest(&mut self, cx: &mut Context<Self>) {
        self.records = None;
        self.asked = Asked::Nothing;
        cx.notify();
    }

    fn begin(&mut self, name: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.records = Some(name);
        self.asked = Asked::ForKeys;
        self.walk.go(name);
        let focus = self.walk.focus().clone();
        focus.focus(window, cx);
        cx.notify();
    }

    fn hears(&mut self, event: &KeystrokeEvent, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(name) = self.records.filter(|_| self.walk.is_focused(window)) else {
            return false;
        };
        let key = &event.keystroke;
        let is_bare = !key.modifiers.modified();
        match &*key.key {
            LEAVES
                if is_bare || key.modifiers.number_of_modifiers() == 1 && key.modifiers.shift =>
            {
                return false;
            }
            STOPS if is_bare => self.rest(cx),
            EMPTIES if is_bare => {
                self.settle(|layout, own| layout.emptied(own, name), cx);
            }
            TAKES if is_bare && matches!(self.asked, Asked::ToMove(..)) => self.moves(cx),
            _ => self.weighs(name, key, cx),
        }
        true
    }

    fn weighs(&mut self, name: &'static str, key: &Keystroke, cx: &mut Context<Self>) {
        let key = Keystroke {
            key_char: None,
            ..key.clone()
        };
        let layout = Layout::in_force(cx);
        self.asked = match (layout.refusal(&key), layout.owner(&key, name)) {
            (Some(refusal), _) => Asked::Refused(key, refusal),
            (None, Some(owner)) => Asked::ToMove(key, owner),
            (None, None) => {
                return self.settle(|layout, own| layout.given(own, name, &key), cx);
            }
        };
        cx.notify();
    }

    fn moves(&mut self, cx: &mut Context<Self>) {
        let (Some(name), Asked::ToMove(key, owner)) = (self.records, self.asked.clone()) else {
            return;
        };
        let turn = self.lost.map_or(0, |(_, turn)| turn + 1);
        self.lost = Some((owner, turn));
        self.settle(|layout, own| layout.given(own, name, &key), cx);
    }

    fn settle(&mut self, edit: impl FnOnce(&Layout, &OwnKeys) -> OwnKeys, cx: &mut Context<Self>) {
        let keys = edit(&Layout::in_force(cx), &prefs::read(cx).keys);
        prefs::change(cx, |prefs| prefs.keys = keys);
        self.rest(cx);
    }

    fn restores(&mut self, name: &'static str, cx: &mut Context<Self>) {
        self.settle(|layout, own| layout.restored(own, name), cx);
    }

    fn restores_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let before = prefs::read(cx).keys.clone();
        self.settle(|_, _| OwnKeys::default(), cx);
        let told = Toast::info(say::keys::undo())
            .title(say::keys::are_back())
            .key(ARE_BACK)
            .stays(waits::TO_THINK_BETTER)
            .on_click(move |_, cx| prefs::change(cx, |prefs| prefs.keys = before.clone()));
        toasts::push(told, window, cx);
    }

    fn walked(&mut self, event: &KeyDownEvent, window: &Window, cx: &mut Context<Self>) {
        let is_walk = self.walk.is_focused(window) && !event.keystroke.modifiers.modified();
        if is_walk && self.walk.step(&event.keystroke.key) {
            cx.stop_propagation();
            cx.notify();
        }
    }

    fn below(&self, layout: &Layout, cx: &Context<Self>) -> impl IntoElement + use<> {
        let quiet = cx.theme().muted_foreground;
        let (changed, unread) = (layout.changed(), layout.unread());
        let restore = Button::new(ids::KEYS_RESTORE)
            .label(say::keys::restore_all(changed + unread))
            .word(quiet, cx)
            .on_click(cx.listener(|list, _, window, cx| list.restores_all(window, cx)));
        let told = div()
            .id(ids::KEYS_UNREAD)
            .type_meta()
            .text_color(quiet)
            .child(say::keys::unread(unread))
            .test_support();
        h_flex()
            .w_full()
            .flex_wrap()
            .gap(space::S4)
            .pt(space::S3)
            .when(changed + unread > 0, |below| {
                below.child(div().ml(-press::PAD).child(restore))
            })
            .when(unread > 0, |below| below.child(told))
    }
}

impl Render for KeysList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let layout = Layout::in_force(cx);
        let wanted = self.search.read(cx).value();
        let commands = self.both(&layout, &wanted);
        let order = commands.iter().map(Command::name);
        let order = order.filter(|name| layout.is_movable(name)).collect();
        let held = self.walk.holds(window, cx);
        self.walk.lay(order, None, held);
        let rows: Vec<_> = commands
            .iter()
            .map(|command| self.row(command, &layout, window, cx))
            .collect();
        let nothing = commands
            .is_empty()
            .then(|| say::commands::nothing_with_the_words(wanted.trim()));
        v_flex()
            .id(ids::KEYS_LIST)
            .w_full()
            .pt(measure::INDEX)
            .child(
                blank(ids::KEYS_SEARCH, &self.search)
                    .named(say::keys::search())
                    .sought(),
            )
            .child(
                v_flex()
                    .w_full()
                    .on_key_down(cx.listener(|list, event, window, cx| {
                        list.walked(event, window, cx);
                    }))
                    .children(rows),
            )
            .children(nothing.map(|nothing| {
                div()
                    .py(measure::ROW)
                    .type_body()
                    .text_color(cx.theme().muted_foreground)
                    .child(nothing)
            }))
            .child(self.below(&layout, cx))
            .test_support()
    }
}

pub(super) fn isle(
    scroll: &ScrollHandle,
    sought: &Sought,
    window: &mut Window,
    cx: &mut App,
) -> Isle {
    let scroll = scroll.clone();
    let list = window.use_keyed_state(ids::KEYS_LIST, cx, |window, cx| {
        KeysList::new(scroll, window, cx)
    });
    let title = Chapter::Shortcuts.title().to_lowercase();
    let is_named = sought.fits(&title);
    let wanted = match is_named {
        true => String::new(),
        false => sought.spelled(),
    };
    list.update(cx, |list, cx| list.is_narrowed(wanted, cx));
    let has_any = !list.read(cx).both(&Layout::in_force(cx), "").is_empty();
    let said = if has_any { sought.spelled() } else { title };
    Isle::whole(Chapter::Shortcuts, said, list)
}
