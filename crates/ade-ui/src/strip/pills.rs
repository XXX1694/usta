use std::rc::Rc;
use std::sync::Arc;

use ade_core::{SessionId, TaskSession, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{ContextMenuExt as _, DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, Icon, Sizable as _, StyledExt as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, KeyDownEvent, Pixels, Role, SharedString, TestSupportExt,
    Window, div, transparent_black,
};

use super::Strip;
use super::doors::{divider, frame};
use super::lay::{Lay, Sizes, Wish};
use crate::cockpit::{CenterView, Cockpit};
use crate::focus::Keyboard as _;
use crate::motion::{self, Spread};
use crate::names::Script;
use crate::sidebar::CarriedSession;
use crate::signal::{self, Sign, Told, own, spoken};
use crate::surface::{Plates, chrome_row};
use crate::theme::layout;
use crate::tokens::{Type, face, size, strip as measure};
use crate::widgets::dot;
use crate::words::Words as _;
use crate::{fill, ids, session_menu};

const PLACE: &str = "strip";
const HIDDEN: &str = "strip-more";

type Hidden = (Arc<TaskSession>, Rc<signal::Line>);

#[derive(Clone)]
struct Pill {
    session: Arc<TaskSession>,
    line: Rc<signal::Line>,
    name: Option<SharedString>,
    width: Pixels,
}

impl Pill {
    fn is_marked(&self) -> bool {
        self.line.sign.needs_me()
    }
}

fn state_mark(id: SessionId, sign: Sign, in_more: bool, cx: &App) -> Option<AnyElement> {
    let theme = cx.theme();
    let slot = || h_flex().flex_none().w(measure::MARK).justify_center();
    match sign {
        Sign::Failed => {
            let fell = Icon::new(IconName::X)
                .size(measure::MARK)
                .text_color(theme.danger);
            let mark = match in_more {
                true => slot().id(ids::pill_fell_in_more(id)).child(fell),
                false => slot().id(ids::pill_fell(id)).child(fell),
            };
            Some(mark.test_support().into_any_element())
        }
        sign if sign.needs_me() => {
            let waits = dot(fill::waiting(cx));
            let mark = match in_more {
                true => slot().id(ids::pill_waits_in_more(id)).child(waits),
                false => slot().id(ids::pill_waits(id)).child(waits),
            };
            Some(mark.test_support().into_any_element())
        }
        _ => None,
    }
}

fn sizes() -> Sizes {
    Sizes {
        bare: measure::PILL_PAD * 2. + size::ICON,
        mark: measure::PILL_GAP + measure::MARK.px(),
        before_a_name: measure::PILL_GAP,
        between: measure::BETWEEN,
        more: measure::MORE.px(),
        name_least: measure::NAME_LEAST.px(),
        name_most: measure::NAME_MOST.px(),
    }
}

fn is_chosen(view: &Cockpit, session: SessionId) -> bool {
    match view.view() {
        CenterView::Variants(group) => {
            let open = view.state().ways().open_one(session);
            open.is_some_and(|open| open.id == group)
        }
        _ => view.shown_session() == Some(session),
    }
}

fn listed(view: &Cockpit) -> Vec<Arc<TaskSession>> {
    let mut listed: Vec<Arc<TaskSession>> = Vec::new();
    for group in view.listed_groups() {
        for session in group.sessions {
            if !listed.iter().any(|known| known.id == session.id) {
                listed.push(Arc::clone(session));
            }
        }
    }
    listed
}

impl Strip {
    fn room_for_pills(&self, cx: &App) -> Pixels {
        let window = self.cockpit.read(cx).fit_widths().window;
        let guessed = window - layout::LIGHTS_ROOM - measure::ROOM_BEFORE_IT_IS_SEEN;
        let room = self.room.get().unwrap_or(guessed);
        let around = (measure::INSIDE + layout::HAIRLINE) * 2.;
        let begins = measure::BETWEEN * 2. + layout::HAIRLINE + measure::PILL.px();
        (room - around - begins).max(Pixels::ZERO)
    }

    fn laid(&mut self, window: &Window, cx: &App) -> (Vec<Pill>, Vec<Hidden>) {
        let view = self.cockpit.read(cx);
        let (sessions, now) = (listed(view), time::now());
        let lines: Vec<Rc<signal::Line>> = sessions
            .iter()
            .map(|session| signal::known(session, view, now))
            .collect();
        let chosen = sessions.iter().position(|one| is_chosen(view, one.id));
        let sizes = sizes();
        let script = Script::name(face::META.px());
        let asked = sessions.iter().map(|session| {
            let title = session.shown_title().to_owned();
            (title, session.given_title.is_some())
        });
        let room = self.room_for_pills(cx);
        let names = self
            .names
            .of(asked.collect(), script, sizes.name_most, window, cx);
        let names: Vec<SharedString> = names.to_vec();
        let wish = |(line, name): (&Rc<signal::Line>, &SharedString)| Wish {
            is_marked: line.sign.needs_me(),
            name: script.reaches(name, window, cx).ceil(),
        };
        let wishes: Vec<Wish> = lines.iter().zip(names.iter()).map(wish).collect();
        let lay = Lay::of(room, sizes, &wishes, chosen);
        let pills = lay.shown.iter().map(|at| {
            let room = lay.names[*at];
            let named = room.map(|room| sizes.before_a_name + room);
            Pill {
                session: Arc::clone(&sessions[*at]),
                line: Rc::clone(&lines[*at]),
                name: room.map(|_| names[*at].clone()),
                width: sizes.bare_of(wishes[*at].is_marked) + named.unwrap_or_default(),
            }
        });
        let pills: Vec<Pill> = pills.collect();
        let is_shown = |id: SessionId| pills.iter().any(|pill| pill.session.id == id);
        let all = sessions.iter().zip(&lines);
        let hidden = all.filter(|(session, _)| !is_shown(session.id));
        let hidden = hidden.map(|(session, line)| (Arc::clone(session), Rc::clone(line)));
        let hidden: Vec<Hidden> = hidden.collect();
        (pills, hidden)
    }

    fn plate_under(&mut self, pills: &[Pill], window: &Window, cx: &App) -> Option<AnyElement> {
        let view = self.cockpit.read(cx);
        let mut left = Pixels::ZERO;
        let mut on = None;
        for pill in pills {
            if is_chosen(view, pill.session.id) {
                let spread = Spread {
                    from: left,
                    long: pill.width,
                };
                on = Some((pill.session.id, spread));
            }
            left += pill.width + measure::BETWEEN;
        }
        let moves = !view.is_reading_the_store() && !cx.reduce_motion();
        self.plate.follow(on, |_| moves, motion::now(cx));
        if self.plate.is_gliding() {
            window.request_animation_frame();
        }
        let Spread { from, long } = self.plate.seen()?;
        let plate = div()
            .id(ids::STRIP_PLATE)
            .absolute()
            .top(measure::INSIDE)
            .left(measure::INSIDE + from)
            .w(long)
            .h(measure::PILL)
            .rounded_full()
            .bg(Plates::of_chrome(cx).chosen)
            .test_support();
        Some(plate.into_any_element())
    }

    fn pill(&mut self, pill: &Pill, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let id = pill.session.id;
        let view = self.cockpit.read(cx);
        let chosen = is_chosen(view, id);
        let beside = view.beside_shown().is_some() && view.has_a_column(id) && !chosen;
        let theme = cx.theme();
        let ink = match chosen || pill.is_marked() {
            true => theme.foreground,
            false => fill::control(cx),
        };
        let whole = SharedString::from(pill.session.shown_title().to_owned());
        let name = pill.name.clone().map(|name| {
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(name.clone())
                .test_text(name)
        });
        let waits = state_mark(id, pill.line.sign, false, cx);
        let sign = match matches!(pill.line.sign, Sign::Works(_)) {
            true => self.running_sign(id, PLACE, cx).into_any_element(),
            false => {
                self.running.remove(&id);
                own(id, PLACE)
            }
        };
        let words = h_flex()
            .id(ids::pill_words(id))
            .size_full()
            .gap(measure::PILL_GAP)
            .child(sign)
            .children(name)
            .children(waits)
            .tooltip(Told::when_asked(id, whole.clone(), &self.cockpit));
        let menu = session_menu::menu(&self.cockpit, id);
        let (trees, cockpit) = (self.trees.clone(), self.cockpit.clone());
        let pointed = move |on: bool, cx: &mut App| trees.point_at(on.then_some(id), &cockpit, cx);
        let row = chrome_row(ids::pill(id), beside, pointed, window, cx);
        row.flex_none()
            .h(measure::PILL)
            .w(pill.width)
            .px(measure::PILL_PAD)
            .rounded_full()
            .type_meta()
            .text_color(ink)
            .when(chosen, |row| row.bg(transparent_black()).font_medium())
            .role(Role::Button)
            .aria_label(spoken(&pill.session, &pill.line))
            .aria_selected(chosen)
            .keyboard_ring(cx)
            .kept_by_keyboard()
            .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                this.walk.stand(id);
                let beside = event.modifiers().alt;
                this.cockpit.update(cx, |cockpit, cx| match beside {
                    true => cockpit.open_beside(id, cx),
                    false => cockpit.reach_session(id, cx),
                });
            }))
            .on_drag(CarriedSession::of(id, whole), CarriedSession::shadow)
            .child(words)
            .test_support()
            .map(|row| self.walk.stop(id, row))
            .context_menu(menu)
            .occlude(true)
            .into_any_element()
    }

    fn more(&self, hidden: &[Hidden], cx: &Context<Self>) -> Option<AnyElement> {
        if hidden.is_empty() {
            return None;
        }
        let waiting = hidden.iter().filter(|(_, line)| line.sign.needs_me());
        let waiting = waiting.count();
        let told = match waiting {
            0 => say::home::more(hidden.len()),
            waiting => {
                let (more, need) = (
                    say::home::more(hidden.len()),
                    say::window::need_you(waiting),
                );
                format!("{more}, {need}")
            }
        };
        let cockpit = self.cockpit.clone();
        let rows: Vec<Hidden> = hidden.to_vec();
        let figure = SharedString::from(format!("+{}", hidden.len()));
        let more = Button::new(ids::STRIP_MORE)
            .xsmall()
            .label(figure)
            .word(cx.theme().muted_foreground, cx)
            .accessibility_label(SharedString::from(told))
            .dropdown_menu(move |menu, _, _| {
                let menu = menu.scrollable(true).max_h(measure::MORE_TALL);
                rows.iter().fold(menu, |menu, (session, line)| {
                    let (id, cockpit) = (session.id, cockpit.clone());
                    let (agent, sign) = (session.agent, line.sign);
                    let name = SharedString::from(session.shown_title().to_owned());
                    let row = PopupMenuItem::element(move |_, cx| {
                        h_flex()
                            .id(ids::pill_in_more(id))
                            .w(measure::MORE_WIDE)
                            .gap(measure::PILL_GAP)
                            .child(own(id, HIDDEN))
                            .child(div().flex_1().min_w_0().truncate().child(name.clone()))
                            .children(state_mark(id, sign, true, cx))
                            .children(
                                (!sign.needs_me()).then(|| signal::sign(agent, sign, false, cx)),
                            )
                            .test_support()
                    });
                    menu.item(row.accessibility_label(spoken(session, line)).on_click(
                        move |_, _, cx| {
                            cockpit.update(cx, |cockpit, cx| cockpit.reach_session(id, cx));
                        },
                    ))
                })
            });
        let waits = (waiting > 0).then(|| {
            div()
                .id(ids::STRIP_MORE_WAITS)
                .flex_none()
                .child(dot(fill::waiting(cx)))
                .test_support()
        });
        let place = h_flex()
            .flex_none()
            .w(measure::MORE)
            .justify_center()
            .overflow_hidden()
            .children(waits)
            .child(more);
        Some(place.into_any_element())
    }

    pub(super) fn pills(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (pills, hidden) = self.laid(window, cx);
        let order: Vec<SessionId> = pills.iter().map(|pill| pill.session.id).collect();
        let open = self.cockpit.read(cx).shown_session();
        let held = self.walk.holds(window, cx);
        self.walk.lay(order, open, held);
        let plate = self.plate_under(&pills, window, cx);
        let drawn: Vec<AnyElement> = pills
            .iter()
            .map(|pill| self.pill(pill, window, cx))
            .collect();
        let more = self.more(&hidden, cx);
        let (over, under) = (self.cockpit.clone(), self.cockpit.clone());
        let has_pills = !drawn.is_empty() || more.is_some();
        frame(cx)
            .id(ids::STRIP_PILLS)
            .relative()
            .role(Role::Group)
            .aria_label(say::commands::sessions())
            .on_mouse_move(move |_, _, cx| over.update(cx, |over, cx| over.point_at_the_list(cx)))
            .on_hover(move |is_over, _, cx| {
                if !is_over {
                    under.update(cx, |under, cx| under.point_away_from_the_list(cx));
                }
            })
            .on_key_down(cx.listener(Self::walked))
            .children(plate)
            .children(drawn)
            .children(more)
            .when(has_pills, |pills| pills.child(divider(cx)))
            .child(self.begins(window, cx))
            .test_support()
            .into_any_element()
    }

    fn walked(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.walk.is_focused(window) || event.keystroke.modifiers.modified() {
            return;
        }
        let step = match event.keystroke.key.as_str() {
            "left" => "up",
            "right" => "down",
            key @ ("home" | "end") => key,
            _ => return,
        };
        if self.walk.step(step) {
            cx.stop_propagation();
            cx.notify();
        }
    }
}
