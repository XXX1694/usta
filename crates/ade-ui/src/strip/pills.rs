use std::rc::Rc;
use std::sync::Arc;

use ade_core::{SessionId, TaskSession, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, Icon, StyledExt as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, KeyDownEvent, Pixels, Role, SharedString, TestSupportExt,
    Window, div, transparent_black,
};

use super::Strip;
use super::doors::{divider, frame, hinted};
use super::lay::{Lay, Sizes, Wish};
use crate::cockpit::{CenterView, Cockpit};
use crate::focus::Keyboard as _;
use crate::names::{CUT, Script, short_title};
use crate::sidebar::{CarriedSession, Placed};
use crate::signal::{self, Sign, Told, own, spoken};
use crate::surface::{Plates, chrome_row};
use crate::theme::layout;
use crate::tokens::{Type, face, size, strip as measure};
use crate::widgets::dot;
use crate::{fill, ids, session_menu};

const PLACE: &str = "strip";
pub(super) type Hidden = (Arc<TaskSession>, Rc<signal::Line>);

#[derive(Clone)]
pub(super) struct Pill {
    pub(super) session: Arc<TaskSession>,
    pub(super) line: Rc<signal::Line>,
    name: Option<SharedString>,
    pub(super) width: Pixels,
}

impl Pill {
    fn is_marked(&self) -> bool {
        self.line.sign.needs_me()
    }
}

impl Placed for Pill {
    type Place = SessionId;

    fn place(&self) -> SessionId {
        self.session.id
    }

    fn room(&self) -> Pixels {
        self.width + measure::BETWEEN
    }
}

pub(super) fn state_mark(id: SessionId, sign: Sign, in_more: bool, cx: &App) -> Option<AnyElement> {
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
        name_whole: measure::NAME_WHOLE.px(),
    }
}

pub(super) fn is_chosen(view: &Cockpit, session: SessionId) -> bool {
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
    let open = view.shown_session().filter(|open| {
        let is_in_a_group = view.state().ways().open_one(*open).is_some();
        !is_in_a_group && !listed.iter().any(|known| known.id == *open)
    });
    listed.extend(open.and_then(|open| view.known_session(open)));
    listed
}

fn grown(
    session: &TaskSession,
    short: &[SharedString],
    at: usize,
    (wish, given): (&Wish, Pixels),
    reaches: &impl Fn(&str) -> Pixels,
) -> Option<SharedString> {
    if given <= wish.name {
        return None;
    }
    let title = session.shown_title();
    let is_given = session.given_title.is_some();
    let name = SharedString::from(short_title(title, is_given, |name| reaches(name) <= given));
    let mut others = short.iter().enumerate().filter(|(other, _)| *other != at);
    let is_alike = name != title && others.any(|(_, other)| *other == name);
    (!is_alike && reaches(&name) <= given).then_some(name)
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

    pub(super) fn laid(&mut self, window: &Window, cx: &App) -> (Vec<Pill>, Vec<Hidden>) {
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
        let reaches = |text: &str| script.reaches(text, window, cx).ceil();
        let asked = lines.iter().zip(names.iter()).zip(&sessions);
        let wish =
            |((line, name), session): ((&Rc<signal::Line>, &SharedString), &Arc<TaskSession>)| {
                let whole = match name.ends_with(CUT) {
                    true => session.shown_title(),
                    false => name,
                };
                Wish {
                    is_marked: line.sign.needs_me(),
                    name: reaches(name),
                    whole: reaches(whole),
                }
            };
        let wishes: Vec<Wish> = asked.map(wish).collect();
        let named = |at: usize, given: Pixels| {
            let wished = (&wishes[at], given);
            grown(&sessions[at], &names, at, wished, &reaches)
        };
        let takes = |at: usize, given: Pixels| match named(at, given) {
            Some(name) => reaches(&name),
            None => given.min(wishes[at].name),
        };
        let lay = Lay::of(room, sizes, &wishes, chosen, &takes);
        let pills = lay.shown.iter().map(|at| {
            let named = lay.names[*at].map(|given| match named(*at, given) {
                Some(name) => (reaches(&name), name),
                None => (given, names[*at].clone()),
            });
            let wide = named.as_ref().map(|(wide, _)| sizes.before_a_name + *wide);
            Pill {
                session: Arc::clone(&sessions[*at]),
                line: Rc::clone(&lines[*at]),
                name: named.map(|(_, name)| name),
                width: sizes.bare_of(wishes[*at].is_marked) + wide.unwrap_or_default(),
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

    pub(super) fn pill(
        &mut self,
        pill: &Pill,
        wears: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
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
            .children(waits);
        let told = Told::when_asked(id, whole.clone(), &self.cockpit);
        let words = hinted(words, false, window, cx, told);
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
            .when(chosen, |row| match wears {
                true => row.bg(Plates::of_chrome(cx).chosen).font_medium(),
                false => row.bg(transparent_black()).font_medium(),
            })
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

    pub(super) fn pills(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (pills, hidden) = self.laid(window, cx);
        let order: Vec<SessionId> = pills.iter().map(|pill| pill.session.id).collect();
        let open = self.cockpit.read(cx).shown_session();
        let held = self.walk.holds(window, cx);
        self.walk.lay(order, open, held);
        let lane = self.lane(pills, window, cx);
        let more = self.more(&hidden, cx);
        let (over, under) = (self.cockpit.clone(), self.cockpit.clone());
        let has_pills = lane.is_some() || more.is_some();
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
            .children(lane)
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
