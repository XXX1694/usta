use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{DiffStat, SessionId, TaskSession, TimelineItem, TracePayload, time};
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyView, App, Entity, SharedString, Window, div};

use super::Line;
use crate::cockpit::{Cockpit, CockpitState};
use crate::format::tokens;
use crate::ids;
use crate::session::first_words;
use crate::tokens::{Type, space, width};

#[derive(Clone)]
pub struct Told {
    pub title: SharedString,
    pub line: Option<SharedString>,
    pub note: Option<SharedString>,
    pub place: Option<SharedString>,
    pub figures: Option<SharedString>,
    pub pinned: Option<SharedString>,
}

struct Said {
    session: Arc<TaskSession>,
    line: Rc<Line>,
    told: Told,
}

#[derive(Default)]
struct Worded(RefCell<Option<Said>>);

impl Worded {
    fn told(
        &self,
        session: &Arc<TaskSession>,
        line: &Rc<Line>,
        tell: impl FnOnce() -> Told,
    ) -> Told {
        let mut worded = self.0.borrow_mut();
        if let Some(said) = worded.as_ref()
            && Arc::ptr_eq(&said.session, session)
            && said.line == *line
        {
            return said.told.clone();
        }
        let told = tell();
        *worded = Some(Said {
            session: Arc::clone(session),
            line: Rc::clone(line),
            told: told.clone(),
        });
        told
    }
}

fn came_out(session: &TaskSession, state: &CockpitState) -> Option<String> {
    let items = state.timeline(session.id)?.items().iter().rev();
    let last = items
        .take_while(|item| !matches!(item, TimelineItem::Prompt(_)))
        .find_map(|item| match item {
            TimelineItem::Text(event) => Some(event),
            _ => None,
        })?;
    let words = match &last.payload {
        TracePayload::Text { text } => first_words(text),
        _ => first_words(&last.said()),
    };
    Some(words).filter(|words| !words.is_empty())
}

pub fn changed(diff: DiffStat) -> Option<String> {
    let lines = [("+", diff.added), ("−", diff.removed)]
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(sign, count)| format!("{sign}{}", tokens(u64::from(count))));
    let lines: Vec<String> = lines.collect();
    (!lines.is_empty()).then(|| lines.join(" "))
}

fn figures(session: &TaskSession) -> String {
    let steps = session.steps_now().unwrap_or_default();
    let steps = (steps.total > 0).then(|| format!("{}/{}", steps.done, steps.total));
    let lines = changed(session.diff);
    steps.into_iter().chain(lines).collect::<Vec<_>>().join(" ")
}

impl Told {
    pub fn of(session: &TaskSession, line: &Line, cockpit: &Cockpit) -> Self {
        let state = cockpit.state();
        let figures = figures(session);
        let note = match (line.sign.works(), line.sign.needs_me()) {
            (true, _) => session.activity_note.clone(),
            (false, true) => None,
            (false, false) => cockpit
                .small_summary(session)
                .map(say::settings::said_by_a_local_model)
                .or_else(|| came_out(session, state)),
        };
        let place = state.project_of(session);
        let pinned = cockpit
            .is_pinned(session.id)
            .then(|| SharedString::from(say::signal::pinned()));
        Self {
            title: SharedString::from(session.shown_title().to_owned()),
            line: line.said().map(SharedString::from),
            note: note.map(SharedString::from),
            place: place.map(|project| SharedString::from(project.name.clone())),
            figures: (!figures.is_empty()).then(|| SharedString::from(figures)),
            pinned,
        }
    }

    fn now(session: &Arc<TaskSession>, cockpit: &Cockpit, worded: &Worded) -> Self {
        let line = super::known(session, cockpit, time::now());
        worded.told(session, &line, || Self::of(session, &line, cockpit))
    }

    fn named(title: SharedString) -> Self {
        Self {
            title,
            line: None,
            note: None,
            place: None,
            figures: None,
            pinned: None,
        }
    }

    pub fn when_asked(
        id: SessionId,
        name: SharedString,
        cockpit: &Entity<Cockpit>,
    ) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let cockpit = cockpit.clone();
        move |window, cx| {
            let (cockpit, name) = (cockpit.clone(), name.clone());
            let worded = Worded::default();
            let told_now = move |_: &mut Window, cx: &mut App| {
                let view = cockpit.read(cx);
                let session = view.known_session(id);
                let told = session.map(|session| Self::now(&session, view, &worded));
                let told = told.unwrap_or_else(|| Self::named(name.clone()));
                told.drawn(cx)
            };
            Tooltip::element(told_now).build(window, cx)
        }
    }

    fn drawn(&self, cx: &App) -> impl IntoElement + use<> {
        let quiet = cx.theme().muted_foreground;
        let beneath = h_flex()
            .gap(space::S3)
            .tabular()
            .text_color(quiet)
            .children(self.pinned.clone().map(|pinned| {
                div()
                    .child(pinned.clone())
                    .test_text(pinned)
            }))
            .children(self.place.clone())
            .children(self.figures.clone());
        let note = self.note.clone();
        let line = self.line.clone();
        v_flex()
            .id(ids::SESSION_TOLD)
            .max_w(width::POPOVER)
            .py(space::S1)
            .type_meta()
            .child(div().font_medium().child(self.title.clone()))
            .children(line.map(|line| div().child(line.clone()).test_text(line)))
            .children(note.map(|note| div().text_color(quiet).child(note)))
            .child(beneath)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use ade_core::{SessionTask, TaskState};

    use super::*;
    use crate::signal::Sign;

    fn line(text: &str) -> Rc<Line> {
        Rc::new(Line {
            sign: Sign::Ready,
            text: Some(text.to_owned()),
            lasts: None,
            shorter: None,
            proof: None,
            steps: None,
        })
    }

    #[test]
    fn the_words_of_a_tooltip_are_made_anew_only_when_its_row_says_something_else() {
        let session = Arc::new(TaskSession::new("Face ID", "", "/work/harbor_app"));
        let (worded, made) = (Worded::default(), Cell::new(0));
        let told = |session: &Arc<TaskSession>, said: &str| {
            let tell = || {
                made.set(made.get() + 1);
                Told::named(SharedString::from(said.to_owned()))
            };
            worded.told(session, &line(said), tell).title
        };
        assert_eq!(told(&session, "Running tests"), "Running tests");
        for _frame in 0..60 {
            assert_eq!(told(&session, "Running tests"), "Running tests");
        }
        assert_eq!(made.get(), 1, "sixty frames with the same words");

        assert_eq!(told(&session, "Ready, tests passed"), "Ready, tests passed");
        assert_eq!(made.get(), 2, "the row says something else");
        let heard_again = Arc::new((*session).clone());
        told(&heard_again, "Ready, tests passed");
        assert_eq!(made.get(), 3, "the session was told anew");
    }

    #[test]
    fn the_figures_count_steps_and_changed_lines() {
        let mut session = TaskSession::new("Biometric unlock", "", "/work/harbor_app");
        assert_eq!(figures(&session), "");
        let mut done = SessionTask::new("Add a port");
        done.state = TaskState::Done;
        session.tasks = vec![done, SessionTask::new("Cover it with tests")];
        assert_eq!(figures(&session), "1/2");
        for task in &mut session.tasks {
            task.is_current = false;
        }
        assert_eq!(figures(&session), "", "nobody speaks of that plan any more");
        for task in &mut session.tasks {
            task.is_current = true;
        }
        session.diff = DiffStat {
            added: 1_240,
            removed: 4,
            files: 3,
        };
        assert_eq!(figures(&session), "1/2 +1.2k −4");
        session.diff.removed = 0;
        assert_eq!(figures(&session), "1/2 +1.2k");
    }
}
