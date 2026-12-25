use ade_core::{EventId, SessionId, TimelineItem};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::{App, Context, Entity, Window};

use super::SessionView;
use super::goal::{Goal, GoalSignal, signal};
use super::items::body_of;
use crate::closed::Part;
use crate::cockpit::{Fork, Forks, hour};
use crate::ids;
use crate::widgets::inline_icon;
use crate::words::Words as _;

pub(super) fn apart(view: &Entity<SessionView>, message: EventId, cx: &App) -> Vec<PopupMenuItem> {
    let Forks { here, in_its_own } = view.read(cx).may_go_on_apart(cx);
    let item = |label: &'static str, in_its_own: bool| {
        let view = view.clone();
        PopupMenuItem::new(label).on_click(move |_, window, cx| {
            let view = view.clone();
            window.defer(cx, move |window, cx| {
                view.update(cx, |view, cx| {
                    view.goes_on_apart(message, in_its_own, window, cx);
                });
            });
        })
    };
    let own = match here {
        true => say::fork::in_its_own(),
        false => say::fork::goes_on_apart(),
    };
    let here = here.then(|| item(say::fork::goes_on_apart(), false));
    let own = in_its_own.then(|| item(own, true));
    here.into_iter().chain(own).collect()
}

impl SessionView {
    fn may_go_on_apart(&self, cx: &App) -> Forks {
        let shown = self.shown.filter(|_| Part::Fork.is_open());
        shown.map_or_else(Forks::default, |id| {
            self.cockpit.read(cx).may_go_on_apart(id)
        })
    }

    fn goes_on_apart(
        &self,
        after: EventId,
        in_its_own: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(of) = self.shown else {
            return;
        };
        let fork = Fork {
            of,
            after,
            in_its_own,
        };
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.goes_on_apart(fork, window, cx));
    }

    fn last_message(&self, session: SessionId, cx: &App) -> Option<EventId> {
        let timeline = self.cockpit.read(cx).state().timeline(session)?;
        let mut items = timeline.items().iter().rev();
        items.find_map(|item| match item {
            TimelineItem::Prompt(event) => Some(event.id),
            _ => None,
        })
    }

    pub(crate) fn continues_apart(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Forks { here, in_its_own } = self.may_go_on_apart(cx);
        let last = self
            .shown
            .and_then(|session| self.last_message(session, cx));
        if let Some(last) = last.filter(|_| here || in_its_own) {
            self.goes_on_apart(last, !here, window, cx);
        }
    }

    fn message_of_the_goal(&self, goal: &Goal, cx: &App) -> Option<EventId> {
        let timeline = self.cockpit.read(cx).state().timeline(self.shown?)?;
        let set = Some(GoalSignal::Set(goal.condition.clone()));
        let mut items = timeline.items().iter().rev();
        items.find_map(|item| match item {
            TimelineItem::Prompt(event) if signal(body_of(event)) == set => Some(event.id),
            _ => None,
        })
    }

    pub(super) fn way_before_the_goal(&self, goal: &Goal, cx: &Context<Self>) -> Option<Button> {
        let message = self.message_of_the_goal(goal, cx)?;
        let point = self.leads_back_to(message, cx)?;
        let label = say::fork::before_the_goal(hour(point.taken_at));
        let button = Button::new(ids::GOAL_BACK)
            .icon(inline_icon(IconName::Undo2))
            .word(cx.theme().muted_foreground, cx)
            .accessibility_label(label.clone())
            .tooltip(label)
            .on_click(cx.listener(move |view, _, window, cx| {
                view.opens_the_return(message, window, cx);
            }));
        Some(button)
    }
}
