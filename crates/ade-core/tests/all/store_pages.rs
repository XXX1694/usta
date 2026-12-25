use std::collections::HashSet;
use std::sync::Arc;

use ade_core::{
    BusEvent, EventId, GateStatus, Page, PageMark, SessionId, Stage, Store, TaskSession, Teams,
    Timeline, ToolStatus, TraceEvent, TraceKind, TracePayload,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;

const MOST: usize = 40;

struct Long {
    store: Store,
    session: SessionId,
    events: Vec<TraceEvent>,
    at: DateTime<Utc>,
}

impl Long {
    fn new() -> Self {
        let store = Store::open_in_memory().unwrap();
        let session = TaskSession::new("Long", "", "/work/shop");
        store.upsert_session(&session).unwrap();
        Self {
            store,
            session: session.id,
            events: Vec::new(),
            at: DateTime::from_timestamp(1_790_000_000, 0).unwrap(),
        }
    }

    fn put(&mut self, kind: TraceKind, payload: TracePayload, parent: Option<EventId>) -> EventId {
        self.at += TimeDelta::seconds(1);
        let summary = format!("{kind:?} {}", self.events.len());
        let mut event = TraceEvent::new(self.session, Stage::Direct, "claude", kind, summary)
            .with_payload(payload)
            .with_timestamps(self.at, Some(self.at));
        event.parent_id = parent;
        let id = event.id;
        self.events.push(event);
        id
    }

    fn says(&mut self, kind: TraceKind) -> EventId {
        let text = format!("words {}", self.events.len());
        self.put(kind, TracePayload::Text { text }, None)
    }

    fn reads(&mut self, parent: Option<EventId>) -> EventId {
        let payload = TracePayload::Tool {
            tool: "Read".to_owned(),
            input: json!({ "file_path": format!("/work/shop/{}.rs", self.events.len()) }),
            output: Some("fn main() {}".to_owned()),
            status: ToolStatus::Completed,
        };
        self.put(TraceKind::ToolCall, payload, parent)
    }

    fn launches(&mut self, parent: Option<EventId>) -> EventId {
        let payload = TracePayload::Tool {
            tool: "Agent".to_owned(),
            input: json!({ "subagent_type": "builder", "description": "Build it" }),
            output: Some("Built".to_owned()),
            status: ToolStatus::Completed,
        };
        self.put(TraceKind::Subagent, payload, parent)
    }

    fn edits(&mut self, file: &str, parent: Option<EventId>) -> EventId {
        let payload = TracePayload::FileEdit {
            path: file.to_owned(),
            added: 2,
            removed: 1,
            diff: format!("@@ -1 +1 @@ {}", self.events.len()),
        };
        self.put(TraceKind::FileEdit, payload, parent)
    }

    fn checks(&mut self, check: &str, status: GateStatus) -> EventId {
        let payload = TracePayload::Gate {
            check: check.to_owned(),
            command: check.to_owned(),
            status,
            output: String::new(),
            ended: None,
        };
        self.put(TraceKind::GateCheck, payload, None)
    }

    fn turn(&mut self, calls: usize) {
        self.says(TraceKind::Prompt);
        for call in 0..calls {
            if call % 7 == 0 {
                self.says(TraceKind::Message);
            }
            self.reads(None);
        }
        self.says(TraceKind::Message);
    }

    fn keep(&self) {
        let events = self.events.iter().cloned();
        let events: Vec<_> = events
            .map(|event| BusEvent::Trace(Arc::new(event)))
            .collect();
        self.store.record(&events).unwrap();
    }

    fn told(&self, events: &[TraceEvent]) -> Timeline {
        Timeline::from_events(events.iter().cloned().map(Arc::new))
    }

    fn pages(&self) -> Vec<Page> {
        let mut pages = vec![self.store.last_page(self.session, MOST).unwrap().page];
        while let Some(mark) = pages.last().unwrap().begins_at {
            pages.push(self.store.page_before(self.session, mark, MOST).unwrap());
            assert!(pages.len() < 1_000, "the pages come to an end");
        }
        pages
    }
}

fn with_everything() -> Long {
    let mut long = Long::new();
    long.turn(30);
    long.says(TraceKind::Prompt);
    let outer = long.launches(None);
    let inner = long.launches(Some(outer));
    for turn in 0..12 {
        for _ in 0..9 {
            long.reads(Some(inner));
            long.reads(Some(outer));
        }
        long.turn(5 + turn * 9);
    }
    long.reads(Some(outer));
    long.turn(200);
    long.keep();
    long
}

#[test]
fn the_pages_of_a_session_are_the_whole_session() {
    let long = with_everything();
    let pages = long.pages();
    assert!(pages.len() > 5, "{}", pages.len());

    let last = &pages[0].events;
    let mut told = long.told(last);
    for page in &pages[1..] {
        told.retell(page.events.iter().cloned());
    }
    let whole = long.told(&long.events);
    assert_eq!(told.items(), whole.items());

    let seen: HashSet<EventId> = pages
        .iter()
        .flat_map(|page| page.events.iter().map(|event| event.id))
        .collect();
    assert_eq!(seen.len(), long.events.len());
}

#[test]
fn a_page_begins_where_no_row_is_cut_and_stays_small() {
    let long = with_everything();
    for page in long.pages() {
        let Some(mark) = page.begins_at else {
            continue;
        };
        let own = page
            .events
            .iter()
            .filter(|event| PageMark::of(event) >= mark);
        let first = own.clone().next().unwrap();
        assert!(matches!(first.kind, TraceKind::Prompt | TraceKind::Message));
        assert_eq!(first.parent_id, None);
        let at_the_top = own.filter(|event| event.parent_id.is_none()).count();
        assert!(at_the_top <= MOST * 2, "{at_the_top}");
    }
}

#[test]
fn a_subagent_on_a_page_is_there_whole() {
    let long = with_everything();
    let whole = long.told(&long.events);
    for page in long.pages() {
        let told = long.told(&page.events);
        for item in told.items().iter().filter(|item| item.is_subagent()) {
            let known = whole.items().iter().find(|known| known.key() == item.key());
            assert_eq!(Some(item), known, "every step of it counts");
        }
    }
}

#[test]
fn a_session_that_fits_is_one_page() {
    let mut long = Long::new();
    long.turn(10);
    long.keep();
    let last = long.store.last_page(long.session, MOST).unwrap();
    assert_eq!(last.page.events, long.events);
    assert_eq!(last.page.begins_at, None);
    assert!(last.crew.is_empty() && last.prompts.is_empty());
    let none = long.store.last_page(SessionId::new(), MOST).unwrap();
    assert_eq!(none.page, Page::default());
}

#[test]
fn a_turn_without_an_end_is_cut_all_the_same() {
    let mut long = Long::new();
    long.says(TraceKind::Prompt);
    for _ in 0..500 {
        long.reads(None);
    }
    long.keep();
    let pages = long.pages();
    assert!(pages.iter().all(|page| page.events.len() <= MOST * 2));
    let read: usize = pages.iter().map(|page| page.events.len()).sum();
    assert_eq!(read, long.events.len());
}

#[test]
fn what_came_before_the_page_is_known_without_reading_it() {
    let mut long = Long::new();
    long.says(TraceKind::Prompt);
    let agent = long.launches(None);
    long.reads(Some(agent));
    let step = TracePayload::Device {
        platform: "ios".to_owned(),
        action: "tap".to_owned(),
        detail: "Wait".to_owned(),
        capture: None,
    };
    let tapped = long.put(TraceKind::DeviceAction, step, None);
    for _ in 0..20 {
        long.turn(20);
    }
    long.keep();

    let last = long.store.last_page(long.session, MOST).unwrap();

    let prompts = long
        .events
        .iter()
        .filter(|event| event.kind == TraceKind::Prompt);
    let here = last
        .page
        .events
        .iter()
        .filter(|event| event.kind == TraceKind::Prompt);
    assert_eq!(last.prompts.len() + here.count(), prompts.count());
    assert_eq!(last.steps.len(), 1);
    assert_eq!(last.steps[0].id, tapped);
    let every = last.crew.iter().chain(&last.page.events);
    let crew = Teams::from_events(every);
    let whole = Teams::from_events(&long.events);
    let at = long.at;
    assert_eq!(
        crew.latest().unwrap().picture(at),
        whole.latest().unwrap().picture(at)
    );

    let mut told = long.told(&last.page.events);
    told.remember_steps(last.steps.into_iter().map(Arc::new).collect());
    told.retell(last.page.events.iter().cloned());
    assert_eq!(told.device_steps().count(), 1);
    assert!(told.row_of(tapped).is_none(), "it is no row of this page");
}

#[test]
fn a_place_far_back_is_read_with_everything_after_it() {
    let long = with_everything();
    let page = long.store.last_page(long.session, MOST).unwrap().page;
    let mark = page.begins_at.unwrap();
    let sought = long.events[60].id;
    let back = long.store.page_back_to(long.session, sought, mark, MOST);
    let back = back.unwrap().unwrap();
    let mut told = long.told(&page.events);
    told.retell(back.events);
    assert!(told.row_of(sought).is_some());
    let from = back.begins_at.unwrap();
    let expected: Vec<_> = long
        .events
        .iter()
        .filter(|event| PageMark::of(event) >= from)
        .collect();
    assert!(expected.iter().all(|event| told.event(event.id).is_some()));
    let here = page.events.last().unwrap().id;
    let known = long
        .store
        .page_back_to(long.session, here, mark, MOST)
        .unwrap();
    assert_eq!(known, None);
}

#[test]
fn a_known_beginning_is_read_again_to_the_end() {
    let mut long = with_everything();
    let page = long.store.last_page(long.session, MOST).unwrap().page;
    long.turn(9);
    long.keep();
    let again = long
        .store
        .last_page_from(long.session, page.begins_at.unwrap())
        .unwrap();
    assert_eq!(again.page.begins_at, page.begins_at);
    let ids: HashSet<EventId> = again.page.events.iter().map(|event| event.id).collect();
    assert!(page.events.iter().all(|event| ids.contains(&event.id)));
    assert!(ids.contains(&long.events.last().unwrap().id));
}

#[test]
fn opening_a_long_session_reads_a_bounded_part_of_it() {
    let mut long = Long::new();
    for _ in 0..12 {
        long.says(TraceKind::Prompt);
        let agent = long.launches(None);
        for _ in 0..900 {
            long.reads(Some(agent));
        }
    }
    long.turn(300);
    long.keep();
    let last = long.store.last_page(long.session, MOST).unwrap();
    assert!(last.page.events.len() <= MOST * 2);
    assert!(last.crew.len() <= 3_000 + 24 + 12, "{}", last.crew.len());
    assert!(long.events.len() > 11_000);
    let known = Teams::from_events(last.crew.iter().chain(&last.page.events));
    let whole = Teams::from_events(&long.events);
    let team = |teams: &Teams| teams.latest().unwrap().picture(long.at).members.len();
    assert_eq!(team(&known), team(&whole));
}

#[test]
fn a_page_may_begin_between_events_of_one_moment() {
    let mut long = Long::new();
    for _ in 0..30 {
        let at = long.at;
        for _ in 0..7 {
            long.at = at;
            long.says(TraceKind::Message);
        }
    }
    long.events.sort_by_key(PageMark::of);
    long.keep();
    let mut pages = long.pages();
    pages.reverse();
    let marks = pages.iter().filter_map(|page| page.begins_at);
    let cuts_a_moment = |mark: &PageMark| {
        let at = long.events.iter().position(|it| PageMark::of(it) == *mark);
        let at = at.unwrap();
        at > 0 && long.events[at - 1].started_at == long.events[at].started_at
    };
    assert!(marks.filter(cuts_a_moment).count() > 2);
    let read: Vec<_> = pages.into_iter().flat_map(|page| page.events).collect();
    assert_eq!(read, long.events, "nothing twice, nothing missing");
}

#[test]
fn files_and_checks_before_the_page_are_known_and_counted_once() {
    let mut long = Long::new();
    long.says(TraceKind::Prompt);
    let agent = long.launches(None);
    for round in 0..3 {
        for file in ["cart.rs", "total.rs", "shop.rs"] {
            long.edits(file, (round == 1).then_some(agent));
        }
        long.checks("tests", GateStatus::Failed);
        long.checks("lint", GateStatus::Passed);
    }
    for _ in 0..12 {
        long.turn(20);
    }
    long.edits("cart.rs", None);
    long.keep();
    let whole = long.told(&long.events);
    let checks = |told: &Timeline| told.checks().map(|it| it.id).collect::<Vec<_>>();

    let last = long.store.last_page(long.session, MOST).unwrap();
    let mut told = long.told(&last.page.events);
    assert_eq!(told.file_changes().len(), 1);
    told.remember_outputs(last.outputs.into_iter().map(Arc::new).collect());
    assert_eq!(told.file_changes(), whole.file_changes());
    assert_eq!(checks(&told), checks(&whole));
    for page in &long.pages()[1..] {
        told.retell(page.events.iter().cloned());
        assert_eq!(told.file_changes(), whole.file_changes());
        assert_eq!(checks(&told), checks(&whole));
    }
    assert!(told.keep_last(50));
    assert_eq!(told.file_changes(), whole.file_changes());
    assert_eq!(checks(&told), checks(&whole));
}
