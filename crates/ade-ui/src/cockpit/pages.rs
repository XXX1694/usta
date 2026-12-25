use std::collections::HashMap;
use std::sync::Arc;

use ade_core::{
    EventId, LastPage, Page, PageMark, SessionId, Store, StoreError, TraceEvent, TracePayload,
};
use ade_words as say;
use gpui_kit::{AppContext as _, Context};

use super::state::TIMELINE_LIMIT;
use super::{Change, Cockpit, CockpitState, Trouble, rests};

const PAGE: usize = 300;

#[derive(Default)]
pub(super) struct Pages {
    open: HashMap<SessionId, Open>,
}

#[derive(Default)]
struct Open {
    begins_at: Option<PageMark>,
    prompts: Vec<(PageMark, String)>,
    is_reading: bool,
    is_closed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Back {
    OnePage,
    To(EventId),
    ToTheBeginning,
}

fn words_of(prompt: &TraceEvent) -> Option<(PageMark, String)> {
    match &prompt.payload {
        TracePayload::Text { text } => Some((PageMark::of(prompt), text.clone())),
        _ => None,
    }
}

fn read(store: &Store, id: SessionId, back: Back, mark: PageMark) -> Result<Page, StoreError> {
    match back {
        Back::OnePage => store.page_before(id, mark, PAGE),
        Back::To(event) => match store.page_back_to(id, event, mark, PAGE)? {
            Some(page) => Ok(page),
            None => store.page_before(id, mark, PAGE),
        },
        Back::ToTheBeginning => store.page_before(id, mark, usize::MAX),
    }
}

impl Pages {
    pub(super) fn forget(&mut self, id: SessionId) {
        self.open.remove(&id);
    }

    pub(super) fn forget_all(&mut self) {
        self.open.clear();
    }

    pub(super) fn begins_at(&self, id: SessionId) -> Option<PageMark> {
        self.open.get(&id)?.begins_at
    }

    pub(super) fn opens(&mut self, id: SessionId, last: &LastPage) {
        let open = Open {
            begins_at: last.page.begins_at,
            prompts: last.prompts.iter().filter_map(words_of).collect(),
            ..Open::default()
        };
        self.open.insert(id, open);
    }
}

pub(super) fn newest(store: &Store, id: SessionId) -> Result<LastPage, StoreError> {
    store.last_page(id, PAGE)
}

impl Cockpit {
    pub fn has_earlier(&self, id: SessionId) -> bool {
        match self.pages.open.get(&id) {
            Some(open) => open.begins_at.is_some() && !open.is_closed,
            None => false,
        }
    }

    pub fn is_reading_earlier(&self, id: SessionId) -> bool {
        self.pages.open.get(&id).is_some_and(|open| open.is_reading)
    }

    pub fn earlier_prompts(&self, id: SessionId) -> impl Iterator<Item = &str> {
        let open = self.pages.open.get(&id).into_iter();
        open.flat_map(|open| open.prompts.iter().rev())
            .map(|(_, text)| text.as_str())
    }

    pub(super) fn begins_anew(&mut self, id: SessionId) {
        self.pages.forget(id);
        self.look_for_earlier(id);
    }

    pub(super) fn look_for_earlier(&mut self, id: SessionId) {
        if let Some(open) = self.pages.open.get_mut(&id) {
            open.is_closed = false;
            return;
        }
        let begins_at = self.state.timeline(id).and_then(|told| told.begins_with());
        if let Some(first) = begins_at.filter(|_| self.store.is_some()) {
            let open = Open {
                begins_at: Some(PageMark::of(first)),
                ..Open::default()
            };
            self.pages.open.insert(id, open);
        }
    }

    pub fn read_earlier(&mut self, id: SessionId, back: Back, cx: &mut Context<Self>) -> bool {
        let Some(store) = self.store.clone().filter(|_| self.has_earlier(id)) else {
            return false;
        };
        let Some(open) = self.pages.open.get_mut(&id).filter(|open| !open.is_reading) else {
            return false;
        };
        let Some(mark) = open.begins_at else {
            return false;
        };
        open.is_reading = true;
        let page = cx.background_spawn(async move { read(&store, id, back, mark) });
        cx.spawn(async move |this, cx| {
            let page = page.await;
            this.update(cx, |this, cx| match page {
                Ok(page) => this.show_earlier(id, page, mark, cx),
                Err(error) => this.earlier_stays_unread(id, &error, cx),
            })
            .ok();
        })
        .detach();
        true
    }

    fn show_earlier(&mut self, id: SessionId, page: Page, mark: PageMark, cx: &mut Context<Self>) {
        let Some(open) = self.pages.open.get_mut(&id) else {
            return;
        };
        open.is_reading = false;
        if open.begins_at != Some(mark) {
            return;
        }
        open.begins_at = page.begins_at;
        let from = page.begins_at;
        open.prompts
            .retain(|(prompt, _)| from.is_some_and(|from| *prompt < from));
        self.state.put_before(id, page.events);
        cx.emit(Change::EarlierRead(id));
        cx.notify();
    }

    fn earlier_stays_unread(&mut self, id: SessionId, error: &StoreError, cx: &mut Context<Self>) {
        if let Some(open) = self.pages.open.get_mut(&id) {
            open.is_reading = false;
            open.is_closed = true;
        }
        self.store_failed(
            error,
            Trouble::new(
                "history",
                say::cockpit::earlier_messages_could_not(),
                say::cockpit::open_session_again_to(),
            ),
            cx,
        );
        cx.emit(Change::EarlierRead(id));
    }
}

pub(super) fn settled(events: Vec<TraceEvent>) -> impl Iterator<Item = Arc<TraceEvent>> {
    events.into_iter().map(|event| Arc::new(event.settled()))
}

impl CockpitState {
    pub(super) fn retell(&mut self, id: SessionId, stored: LastPage) -> Option<bool> {
        let status = self.session(id).map(|session| session.agent_status)?;
        let as_it_stands = self.as_it_stands(id);
        let timeline = self.timelines.entry(id).or_default();
        if !stored.page.events.iter().any(|event| timeline.lacks(event)) {
            return None;
        }
        let page: Vec<_> = stored.page.events.into_iter().map(&as_it_stands).collect();
        let crew = stored.crew.into_iter().map(&as_it_stands);
        let everyone: Vec<TraceEvent> = crew.chain(page.clone()).collect();
        self.teams.retell(id, &everyone, timeline);
        timeline.retell(page);
        if rests(status) {
            timeline.subagents_left();
            self.teams.rests(id);
        }
        Some(self.cut_the_beginning(id))
    }

    pub(super) fn cut_the_beginning(&mut self, id: SessionId) -> bool {
        let read_back = self.read_back.get(&id).copied().unwrap_or_default();
        let Some(timeline) = self.timelines.get_mut(&id) else {
            return false;
        };
        if timeline.len() <= TIMELINE_LIMIT + read_back {
            return false;
        }
        timeline.keep_last(TIMELINE_LIMIT * 3 / 4);
        self.read_back.remove(&id);
        true
    }

    pub(super) fn know_what_was_before(
        &mut self,
        id: SessionId,
        crew: Vec<TraceEvent>,
        steps: Vec<TraceEvent>,
        outputs: Vec<TraceEvent>,
    ) {
        let rested = self.session(id).is_some_and(|it| rests(it.agent_status));
        let Some(timeline) = self.timelines.get_mut(&id) else {
            return;
        };
        timeline.remember_steps(settled(steps).collect());
        timeline.remember_outputs(settled(outputs).collect());
        if crew.is_empty() {
            return;
        }
        let crew: Vec<TraceEvent> = crew.into_iter().map(TraceEvent::settled).collect();
        self.teams.retell(id, &crew, timeline);
        if rested {
            self.teams.rests(id);
        }
    }

    pub(super) fn put_before(&mut self, id: SessionId, events: Vec<TraceEvent>) {
        let rested = self.session(id).is_some_and(|it| rests(it.agent_status));
        let as_it_stands = self.as_it_stands(id);
        let Some(timeline) = self.timelines.get_mut(&id) else {
            return;
        };
        let before = timeline.len();
        timeline.retell(events.into_iter().map(as_it_stands));
        if rested {
            timeline.subagents_left();
        }
        *self.read_back.entry(id).or_default() += timeline.len().saturating_sub(before);
    }
}
