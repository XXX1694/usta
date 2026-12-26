use std::sync::Arc;

use ade_core::timeline::file_name;
use ade_core::{Outcome, QueueDo, QueueStep, QueueTaskId, QueuedTask};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Entity, Pixels, SharedString, TestSupportExt, Window, div};

use super::super::keys::{Keys, Spot};
use super::super::leaf::Leaf;
use super::super::line::{line_frame, sign};
use crate::cockpit::Cockpit;
use crate::queue::{self, morning};
use crate::signal::changed;
use crate::tokens::{Type, home, press, size, space};
use crate::widgets::inline_icon;
use crate::words::Words as _;
use crate::{fill, ids, new_task};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::home) enum Way {
    Review,
    Open,
    Again,
}

#[derive(Clone)]
pub(in crate::home) struct Over {
    pub(in crate::home) id: QueueTaskId,
    task: Arc<QueuedTask>,
    pub(in crate::home) outcome: Outcome,
    pub(in crate::home) name: SharedString,
    pub(in crate::home) result: SharedString,
    pub(in crate::home) notice: Option<SharedString>,
    pub(in crate::home) secret: Option<SharedString>,
    lasted: Option<SharedString>,
    price: Option<SharedString>,
    diff: Option<SharedString>,
    way: Way,
    leaf: Leaf,
}

fn way_of(task: &QueuedTask, has_changes: bool) -> Way {
    match (task.session_id, task.step) {
        (None, _) => Way::Again,
        (Some(_), QueueStep::Done) if has_changes => Way::Review,
        (Some(_), _) => Way::Open,
    }
}

impl Over {
    pub(in crate::home) fn of(task: &Arc<QueuedTask>, leaf: Leaf, cockpit: &Cockpit) -> Self {
        let state = cockpit.state();
        let known = state.queue().morning(task.id).map(|morning| &**morning);
        let session = task.session_id.and_then(|id| state.session(id));
        let diff = session.and_then(|session| changed(session.diff));
        let (lasted, price) = known.map(|it| morning::spent(&it.cost)).unwrap_or_default();
        let morning::Ended { result, more } = morning::ended(task, state.queue());
        let is_changed_since = session
            .and_then(|session| cockpit.proof_of(session))
            .is_some_and(|proof| proof.changed_at > Some(proof.ended_at));
        let (result, more) = match is_changed_since && task.step == QueueStep::Done {
            true => (say::home::not_checked().to_owned(), None),
            false => (result, more),
        };
        let unproven = match task.step {
            QueueStep::Failed => Outcome::Failed,
            QueueStep::Stopped => Outcome::Stopped,
            QueueStep::Skipped => Outcome::Skipped,
            _ => Outcome::NotProven,
        };
        Self {
            id: task.id,
            task: Arc::clone(task),
            outcome: match known {
                Some(morning) if !is_changed_since => morning.outcome,
                _ => unproven,
            },
            name: queue::name(task).into(),
            result: result.into(),
            notice: morning::notice(known, task.resets)
                .or(more)
                .map(SharedString::from),
            secret: morning::secret(known).map(|file| file_name(file).to_owned().into()),
            lasted: lasted.map(SharedString::from),
            price: price.map(SharedString::from),
            way: way_of(task, diff.is_some()),
            diff: diff.map(SharedString::from),
            leaf,
        }
    }

    pub(in crate::home) fn is_grave(&self) -> bool {
        self.secret.is_some()
    }

    pub(super) fn order(&self) -> (Outcome, u32) {
        (self.outcome, self.task.position)
    }

    pub(in crate::home) fn height(&self) -> Pixels {
        match self.leaf {
            Leaf::Annotated => home::LINE_TWO.px(),
            Leaf::Plain if self.figures().is_empty() => home::LINE_TWO.px(),
            Leaf::Plain => home::LINE_TWO.px() + size::META_LINE.px(),
        }
    }

    pub(in crate::home) fn figures(&self) -> Vec<SharedString> {
        let all = [&self.lasted, &self.price, &self.diff];
        let has_worked = self.way != Way::Again;
        let all = all.into_iter().flatten().filter(|_| has_worked);
        all.cloned().collect()
    }

    pub(in crate::home) fn spoken(&self) -> SharedString {
        let result = [Some(&self.result), self.notice.as_ref()];
        let result: Vec<&str> = result.into_iter().flatten().map(|it| &**it).collect();
        let spent = [&self.lasted, &self.price].into_iter().flatten();
        let spent: Vec<&str> = spent.map(|it| &**it).collect();
        say::queue::over_spoken(&*self.name, result.join(" "), spent.join(", ")).into()
    }

    pub(in crate::home) fn goes(
        &self,
        cockpit: &Entity<Cockpit>,
    ) -> impl Fn(&mut Window, &mut App) + Clone + 'static {
        let (cockpit, task, way) = (cockpit.clone(), Arc::clone(&self.task), self.way);
        move |window, cx| {
            cockpit.update(cx, |cockpit, cx| {
                cockpit.tells_the_queue(QueueDo::Seen(vec![task.id]), cx);
                match (way, task.session_id) {
                    (Way::Review, Some(id)) => cockpit.review_session(id, cx),
                    (Way::Open, Some(id)) => cockpit.open_session(id, cx),
                    _ => {}
                }
            });
            if way == Way::Again {
                new_task::again(&cockpit, &task, window, cx);
            }
        }
    }

    pub(in crate::home) fn drawn(
        &self,
        cockpit: &Entity<Cockpit>,
        keys: &Keys,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (spot, goes) = (Spot::Over(self.id), self.goes(cockpit));
        let row = h_flex().id(ids::queue_over(self.id)).size_full();
        let row = keys
            .walkable(row, spot, self.spoken(), goes.clone(), cx)
            .cursor_pointer()
            .gap(space::S4)
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(sign(self.sign(cx)))
                    .child(self.words(cx)),
            )
            .when(self.stands_in_columns(), |row| {
                row.child(self.spent(cx)).child(self.lines(cx))
            })
            .child(
                self.place_of_the_button()
                    .child(self.button(goes, keys.is_here(spot, cx), cx)),
            )
            .test_support()
            .map(|row| keys.stop(spot, row, cx));
        let frame = ids::queue_over_line(self.id);
        line_frame(frame, self.height(), keys, spot, window, cx)
            .child(row)
            .into_any_element()
    }

    fn stands_in_columns(&self) -> bool {
        self.leaf.annotated() && !self.figures().is_empty()
    }

    fn place_of_the_button(&self) -> Div {
        let place = h_flex().flex_none().justify_end();
        match self.way {
            Way::Again => place,
            Way::Review | Way::Open => place.w(home::WAY),
        }
    }

    pub(in crate::home) fn sign(&self, cx: &App) -> impl IntoElement + use<> {
        let (icon, ink) = match self.outcome {
            Outcome::Failed => (IconName::X, cx.theme().danger),
            Outcome::Proven => (IconName::Check, cx.theme().foreground),
            Outcome::NotProven | Outcome::WaitsForYou => (IconName::Check, fill::idle(cx)),
            Outcome::Stopped | Outcome::Skipped => (IconName::Minus, fill::idle(cx)),
        };
        inline_icon(icon).text_color(ink)
    }

    fn quiet(text: SharedString, is_grave: bool, cx: &App) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let ink = match is_grave {
            true => theme.foreground,
            false => theme.muted_foreground,
        };
        div()
            .min_w_0()
            .truncate()
            .type_meta()
            .tabular()
            .text_color(ink)
            .when(is_grave, |line| line.font_medium())
            .child(text.clone())
            .test_text(text)
    }

    fn words(&self, cx: &App) -> Div {
        let name = div()
            .truncate()
            .type_body()
            .font_medium()
            .child(self.name.clone())
            .test_text(self.name.clone());
        let result = div()
            .truncate()
            .type_body()
            .child(self.result.clone())
            .test_text(self.result.clone());
        let notice = self
            .notice
            .clone()
            .map(|notice| Self::quiet(notice, self.is_grave(), cx));
        match self.leaf {
            Leaf::Annotated => h_flex()
                .flex_1()
                .min_w_0()
                .gap(space::S4)
                .child(name.flex_none().w(home::NAME))
                .child(v_flex().flex_1().min_w_0().child(result).children(notice)),
            Leaf::Plain => {
                let told = [Some(&self.result), self.notice.as_ref()];
                let told: Vec<&str> = told.into_iter().flatten().map(|it| &**it).collect();
                let told = SharedString::from(told.join(" "));
                let told = div()
                    .truncate()
                    .type_meta()
                    .child(told.clone())
                    .test_text(told);
                let figures = self.figures();
                let figures = (!figures.is_empty())
                    .then(|| Self::quiet(figures.join(" · ").into(), false, cx));
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(name)
                    .child(told)
                    .children(figures)
            }
        }
    }

    fn spent(&self, cx: &App) -> impl IntoElement + use<> {
        let figures = [&self.lasted, &self.price].into_iter().flatten();
        let figures: Vec<_> = figures
            .map(|figure| Self::quiet(figure.clone(), false, cx))
            .collect();
        v_flex()
            .id(ids::queue_over_spent(self.id))
            .flex_none()
            .w(home::SPENT)
            .items_end()
            .children(figures)
            .test_support()
    }

    fn lines(&self, cx: &App) -> Div {
        let diff = self.diff.clone().map(|diff| Self::quiet(diff, false, cx));
        div().flex_none().w(home::LINES).text_right().children(diff)
    }

    pub(in crate::home) fn button(
        &self,
        goes: impl Fn(&mut Window, &mut App) + 'static,
        is_here: bool,
        cx: &App,
    ) -> Button {
        let label = match self.way {
            Way::Review => say::home::review(),
            Way::Open => say::home::open(),
            Way::Again => say::queue::again(),
        };
        Button::new(ids::queue_over_way(self.id))
            .label(label)
            .word(cx.theme().foreground, cx)
            .flex_none()
            .mr(-press::PAD)
            .tab_stop(is_here)
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                goes(window, cx);
            })
    }
}
