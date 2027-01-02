use std::sync::Arc;

use ade_core::{QueueDo, QueueTaskId, SessionId, TaskSession};
use ade_words::{self as say, figures};
use chrono::{DateTime, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{Sizable as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, App, Entity, Window};

use super::night::picture;
use super::{Entry, summary};
use crate::cockpit::{Absence, Cockpit, HomeKey};
use crate::ids;
use crate::queue::morning::{self, When};
use crate::signal::Sign;
use crate::tokens::{Type, space};

#[derive(Default)]
struct Listed {
    of: Option<Absence>,
    sessions: Vec<SessionId>,
}

#[derive(Clone, Default)]
pub(super) struct Away {
    absence: Option<Absence>,
    sessions: Vec<SessionId>,
}

fn news_of(absence: Absence, cockpit: &Cockpit) -> Vec<SessionId> {
    let sessions = cockpit.state().on_home().into_iter();
    let fresh = sessions.filter(|session| {
        let rested_at = session.rested_at.filter(|_| session.has_news());
        rested_at.is_some_and(|at| absence.covers(at))
    });
    fresh.map(|session| session.id).collect()
}

impl Away {
    pub(super) fn of(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> Self {
        let absence = cockpit.read(cx).absence();
        let mut has_just_opened = false;
        let listed = window.use_keyed_state(ids::HOME_AWAY, cx, |_, _| {
            has_just_opened = true;
            Listed::default()
        });
        if has_just_opened || listed.read(cx).of != absence {
            let news = absence.map(|absence| news_of(absence, cockpit.read(cx)));
            listed.update(cx, |listed, _| {
                listed.of = absence;
                listed.sessions = news.unwrap_or_default();
            });
        }
        Self {
            absence,
            sessions: listed.read(cx).sessions.clone(),
        }
    }

    pub(super) fn absence(&self) -> Option<Absence> {
        self.absence
    }

    pub(super) fn covers(&self, at: DateTime<Utc>) -> bool {
        self.absence.is_some_and(|absence| absence.covers(at))
    }

    pub(super) fn when(&self) -> When {
        match self.absence {
            Some(absence) if absence.is_a_night() => When::Overnight,
            Some(_) => When::Away,
            None => When::Lately,
        }
    }

    pub(super) fn told_whole(cockpit: &Cockpit) -> Self {
        let absence = cockpit.absence();
        let ended_meanwhile = |session: &&Arc<TaskSession>| {
            let at = session.rested_at.zip(absence);
            at.is_some_and(|(at, absence)| absence.covers(at))
        };
        let shown = cockpit.state().on_home().into_iter();
        Self {
            absence,
            sessions: shown.filter(ended_meanwhile).map(|it| it.id).collect(),
        }
    }

    pub(super) fn places(&self, mut entry: Entry) -> Entry {
        let has_ended = matches!(entry.line.sign, Sign::Ready | Sign::Failed);
        if has_ended && self.sessions.contains(&entry.session.id) {
            entry.section = HomeKey::Away;
        }
        entry
    }

    pub(super) fn spans(&self, cockpit: &Cockpit) -> Option<[String; 2]> {
        let lasted = figures::left(self.absence?.seconds());
        let whole = morning::spent_meanwhile(lasted.clone(), cockpit.state().queue());
        Some([whole, lasted])
    }

    pub(super) fn marks(
        &self,
        cockpit: &Entity<Cockpit>,
        cx: &App,
    ) -> Option<impl IntoElement + use<>> {
        let state = cockpit.read(cx).state();
        let is_unseen = |id: &SessionId| state.session(*id).is_some_and(|it| it.has_news());
        let mut unseen = self.sessions.clone();
        unseen.retain(is_unseen);
        let tasks = state.queue().unseen();
        let tasks: Vec<QueueTaskId> = tasks.map(|task| task.id).collect();
        let has_news = !unseen.is_empty() || !tasks.is_empty();
        let has_a_summary = has_news || summary::is_in_the_queue(cockpit.read(cx));
        let has_a_picture = picture::is_there(cockpit.read(cx));
        has_a_summary.then(|| section_acts(cockpit.clone(), unseen, tasks, has_a_picture))
    }

    pub(super) fn beside_the_title(
        &self,
        cockpit: &Entity<Cockpit>,
        fits: &dyn Fn(&str) -> bool,
        cx: &App,
    ) -> Option<impl IntoElement + use<>> {
        let spans = self.spans(cockpit.read(cx))?;
        let span = spans.into_iter().find(|span| fits(span));
        let aside = h_flex().gap(space::S2).tabular().children(span);
        Some(aside.children(self.marks(cockpit, cx)))
    }
}

fn section_acts(
    cockpit: Entity<Cockpit>,
    unseen: Vec<SessionId>,
    tasks: Vec<QueueTaskId>,
    has_a_picture: bool,
) -> impl IntoElement {
    let has_news = !unseen.is_empty() || !tasks.is_empty();
    Button::new(ids::HOME_AWAY_MORE)
        .ghost()
        .xsmall()
        .icon(IconName::Ellipsis)
        .tooltip(say::home::section_actions())
        .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
            let (copied, drawn, cockpit) = (cockpit.clone(), cockpit.clone(), cockpit.clone());
            let (unseen, tasks) = (unseen.clone(), tasks.clone());
            let marks = PopupMenuItem::new(say::home::mark_all_seen());
            let marks = marks.on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| {
                    cockpit.sees(&unseen, cx);
                    if !tasks.is_empty() {
                        cockpit.tells_the_queue(QueueDo::Seen(tasks.clone()), cx);
                    }
                });
            });
            let copies = PopupMenuItem::new(say::home::copy_summary());
            let copies = copies.on_click(move |_, window, cx| {
                summary::copy(&copied, window, cx);
            });
            let draws = PopupMenuItem::new(say::home::copy_picture());
            let draws = draws.on_click(move |_, window, cx| {
                picture::copy(&drawn, window, cx);
            });
            menu.when(has_news, |menu| menu.item(marks))
                .item(copies)
                .when(has_a_picture, |menu| menu.item(draws))
        })
}
