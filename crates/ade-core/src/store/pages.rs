use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension as _, Params, params};

use super::Store;
use super::codec::{bounded, millis, parse_id};
use super::details::row;
use crate::error::StoreError;
use crate::ids::{EventId, SessionId};
use crate::team::STILL_HERE;
use crate::timeline::{MOST_EDITS, is_launch};
use crate::trace::{TraceEvent, TraceKind};

const EARLIER_PROMPTS: usize = 200;
const EARLIER_STEPS: usize = 200;
const EARLIER_CHECKS: usize = 200;
const CREW_EVENTS: usize = 3_000;
const CREW_LANDMARKS: usize = 5_000;
const CREW_TURNS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PageMark {
    at: i64,
    id: EventId,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub events: Vec<TraceEvent>,
    pub begins_at: Option<PageMark>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LastPage {
    pub page: Page,
    pub crew: Vec<TraceEvent>,
    pub steps: Vec<TraceEvent>,
    pub outputs: Vec<TraceEvent>,
    pub prompts: Vec<TraceEvent>,
}

impl PageMark {
    pub fn of(event: &TraceEvent) -> Self {
        Self {
            at: millis(event.started_at),
            id: event.id,
        }
    }

    pub fn event(self) -> EventId {
        self.id
    }
}

const IN_ORDER: &str = "ORDER BY started_at, id";
const NEWEST_FIRST: &str = "ORDER BY started_at DESC, id DESC";
pub(super) const LANDMARK: &str = "kind IN ('prompt', 'subagent', 'letter', 'device_action')";
const OUTPUT: &str = "kind IN ('file_edit', 'gate_check')";
const BEFORE: &str = "session_id = ?1 AND (started_at, id) < (?2, ?3)";

struct Reader<'a> {
    connection: &'a Connection,
    session: String,
}

impl Store {
    pub fn last_page(&self, session: SessionId, most: usize) -> Result<LastPage, StoreError> {
        self.reads(|connection| {
            let reader = Reader::of(connection, session);
            let page = reader.page(None, most)?;
            reader.with_what_came_before(page)
        })
    }

    pub fn last_page_from(
        &self,
        session: SessionId,
        from: PageMark,
    ) -> Result<LastPage, StoreError> {
        self.reads(|connection| {
            let reader = Reader::of(connection, session);
            let page = reader.page_from(from, None)?;
            reader.with_what_came_before(page)
        })
    }

    pub fn what_came_before(
        &self,
        session: SessionId,
        mark: PageMark,
    ) -> Result<LastPage, StoreError> {
        let page = Page {
            events: Vec::new(),
            begins_at: Some(mark),
        };
        self.reads(|connection| Reader::of(connection, session).outputs_before(page, mark))
    }

    pub fn last_turn(
        &self,
        session: SessionId,
        most: usize,
    ) -> Result<Vec<TraceEvent>, StoreError> {
        self.reads(|connection| {
            let reader = Reader::of(connection, session);
            let rest = format!(
                "id IN (SELECT id FROM (SELECT id, kind, parent_id FROM trace_events \
                 WHERE session_id = ?1 {NEWEST_FIRST} LIMIT ?2) \
                 WHERE kind = 'prompt' AND parent_id IS NULL) {NEWEST_FIRST} LIMIT 1"
            );
            let asked = reader.place(&rest, params![reader.session, bounded(most)])?;
            match asked {
                Some(asked) => Ok(reader.between(Some(asked), None)?.events),
                None => Ok(Vec::new()),
            }
        })
    }

    pub fn page_before(
        &self,
        session: SessionId,
        mark: PageMark,
        most: usize,
    ) -> Result<Page, StoreError> {
        self.reads(|connection| Reader::of(connection, session).page(Some(mark), most))
    }

    pub fn page_back_to(
        &self,
        session: SessionId,
        event: EventId,
        before: PageMark,
        most: usize,
    ) -> Result<Option<Page>, StoreError> {
        self.reads(|connection| {
            let reader = Reader::of(connection, session);
            let Some(place) = reader.place_of(event)?.filter(|place| *place < before) else {
                return Ok(None);
            };
            let from = reader.start_at_or_before(place, most)?;
            reader.page_from(from, Some(before)).map(Some)
        })
    }
}

impl<'a> Reader<'a> {
    fn of(connection: &'a Connection, session: SessionId) -> Self {
        Self {
            connection,
            session: session.to_string(),
        }
    }

    fn events(&self, rest: &str, with: impl Params) -> Result<Vec<TraceEvent>, StoreError> {
        row::events(self.connection, &format!("WHERE {rest}"), with)
    }

    fn place(&self, rest: &str, with: impl Params) -> Result<Option<PageMark>, StoreError> {
        let asked = format!("SELECT started_at, id FROM trace_events WHERE {rest}");
        let mut asked = self.connection.prepare_cached(&asked)?;
        let found = asked
            .query_row(with, |row| Ok((row.get(0)?, row.get::<_, String>(1)?)))
            .optional()?;
        found
            .map(|(at, id)| {
                let id = parse_id("trace_events.id", &id)?;
                Ok(PageMark { at, id })
            })
            .transpose()
    }

    fn place_of(&self, event: EventId) -> Result<Option<PageMark>, StoreError> {
        let with = params![self.session, event.to_string()];
        self.place("session_id = ?1 AND id = ?2", with)
    }

    fn page(&self, before: Option<PageMark>, most: usize) -> Result<Page, StoreError> {
        let (at, id) = edge(before);
        let rest = format!("{BEFORE} {NEWEST_FIRST} LIMIT 1 OFFSET ?4");
        let with = params![self.session, at, id, bounded(most.saturating_sub(1))];
        match self.place(&rest, with)? {
            Some(place) => {
                let from = self.start_at_or_before(place, most)?;
                self.page_from(from, before)
            }
            None => self.between(None, before),
        }
    }

    fn start_at_or_before(&self, place: PageMark, most: usize) -> Result<PageMark, StoreError> {
        let opens = |kind: &str| {
            let rest = format!(
                "id IN (SELECT id FROM (SELECT id, kind, parent_id FROM trace_events \
                 WHERE session_id = ?1 AND (started_at, id) <= (?2, ?3) \
                 {NEWEST_FIRST} LIMIT ?4) WHERE kind = '{kind}' AND parent_id IS NULL) \
                 {NEWEST_FIRST} LIMIT 1"
            );
            let with = params![self.session, place.at, place.id.to_string(), bounded(most)];
            self.place(&rest, with)
        };
        match opens("prompt")? {
            Some(prompt) => Ok(prompt),
            None => Ok(opens("message")?.unwrap_or(place)),
        }
    }

    fn page_from(&self, from: PageMark, before: Option<PageMark>) -> Result<Page, StoreError> {
        let earlier = params![self.session, from.at, from.id.to_string()];
        let is_the_first = self.place(&format!("{BEFORE} LIMIT 1"), earlier)?.is_none();
        self.between((!is_the_first).then_some(from), before)
    }

    fn between(
        &self,
        from: Option<PageMark>,
        before: Option<PageMark>,
    ) -> Result<Page, StoreError> {
        let (at, id) = edge(before);
        let (from_at, from_id) = match from {
            Some(from) => (from.at, from.id.to_string()),
            None => (i64::MIN, String::new()),
        };
        let mut events = self.events(
            &format!("{BEFORE} AND (started_at, id) >= (?4, ?5) {IN_ORDER}"),
            params![self.session, at, id, from_at, from_id],
        )?;
        self.bring_the_families(&mut events)?;
        Ok(Page {
            events,
            begins_at: from,
        })
    }

    fn bring_the_families(&self, events: &mut Vec<TraceEvent>) -> Result<(), StoreError> {
        let mut known: HashSet<EventId> = events.iter().map(|event| event.id).collect();
        let mut elders: Vec<EventId> = parents_of(events)
            .filter(|parent| !known.contains(parent))
            .collect();
        while !elders.is_empty() {
            let found = self.events(
                "id IN (SELECT value FROM json_each(?1))",
                [listed(&elders)?],
            )?;
            known.extend(elders.drain(..));
            elders = parents_of(&found)
                .filter(|id| !known.contains(id))
                .collect();
            events.extend(found);
        }
        let mut launches = launches_in(events);
        while !launches.is_empty() {
            let mut found = self.events(
                "parent_id IN (SELECT value FROM json_each(?1))",
                [listed(&launches)?],
            )?;
            found.retain(|event| known.insert(event.id));
            launches = launches_in(&found);
            events.extend(found);
        }
        events.sort_by_key(PageMark::of);
        Ok(())
    }

    fn with_what_came_before(&self, page: Page) -> Result<LastPage, StoreError> {
        let Some(from) = page.begins_at else {
            return Ok(LastPage {
                page,
                ..LastPage::default()
            });
        };
        Ok(LastPage {
            crew: self.crew_before(from)?,
            ..self.outputs_before(page, from)?
        })
    }

    fn outputs_before(&self, page: Page, from: PageMark) -> Result<LastPage, StoreError> {
        let earlier = |among: &str, kind: &str, most: usize| {
            let rest = format!(
                "{BEFORE} AND {among} AND kind = '{kind}' \
                 {NEWEST_FIRST} LIMIT ?4"
            );
            let with = params![self.session, from.at, from.id.to_string(), bounded(most)];
            let found = self.events(&rest, with);
            found.map(|mut found| {
                found.reverse();
                found
            })
        };
        let mut outputs = earlier(OUTPUT, "file_edit", MOST_EDITS)?;
        outputs.extend(earlier(OUTPUT, "gate_check", EARLIER_CHECKS)?);
        Ok(LastPage {
            crew: Vec::new(),
            steps: earlier(LANDMARK, "device_action", EARLIER_STEPS)?,
            outputs,
            prompts: earlier(LANDMARK, "prompt", EARLIER_PROMPTS)?,
            page,
        })
    }

    fn crew_before(&self, from: PageMark) -> Result<Vec<TraceEvent>, StoreError> {
        let Some(since) = self.last_turns_of_a_crew(from)? else {
            return Ok(Vec::new());
        };
        let mut crew = self.events(
            &format!("{BEFORE} AND {LANDMARK} AND kind <> 'device_action' {NEWEST_FIRST} LIMIT ?4"),
            params![
                self.session,
                from.at,
                from.id.to_string(),
                bounded(CREW_LANDMARKS)
            ],
        )?;
        let prompts = crew.iter().filter(|event| event.kind == TraceKind::Prompt);
        let mut steps = Vec::new();
        for prompt in prompts.take(EARLIER_PROMPTS) {
            steps.extend(self.last_step_of_an_agent(PageMark::of(prompt))?);
        }
        steps.extend(self.events(
            &format!("{BEFORE} AND (started_at, id) >= (?4, ?5) {NEWEST_FIRST} LIMIT ?6"),
            params![
                self.session,
                from.at,
                from.id.to_string(),
                since.at,
                since.id.to_string(),
                bounded(CREW_EVENTS)
            ],
        )?);
        let mut known: HashSet<EventId> = crew.iter().map(|event| event.id).collect();
        crew.extend(steps.into_iter().filter(|step| known.insert(step.id)));
        crew.sort_by_key(PageMark::of);
        Ok(crew)
    }

    fn last_step_of_an_agent(&self, before: PageMark) -> Result<Vec<TraceEvent>, StoreError> {
        let since = before.at.saturating_sub(STILL_HERE.num_milliseconds());
        self.events(
            &format!(
                "{BEFORE} AND started_at >= ?4 AND parent_id IS NOT NULL {NEWEST_FIRST} LIMIT 1"
            ),
            params![self.session, before.at, before.id.to_string(), since],
        )
    }

    fn last_turns_of_a_crew(&self, from: PageMark) -> Result<Option<PageMark>, StoreError> {
        let mut asked = self.connection.prepare_cached(&format!(
            "SELECT kind = 'prompt', started_at, id FROM trace_events INDEXED BY \
             trace_events_landmarks WHERE {BEFORE} AND {LANDMARK} \
             AND kind IN ('prompt', 'subagent') {NEWEST_FIRST}"
        ))?;
        let mut rows = asked.query(params![self.session, from.at, from.id.to_string()])?;
        let (mut turns, mut has_a_crew, mut since) = (0, false, None);
        while let Some(row) = rows.next()? {
            let place = PageMark {
                at: row.get(1)?,
                id: parse_id("trace_events.id", &row.get::<_, String>(2)?)?,
            };
            let is_a_prompt: bool = row.get(0)?;
            if !is_a_prompt {
                has_a_crew = true;
                since = Some(place);
            } else if std::mem::take(&mut has_a_crew) {
                since = Some(place);
                turns += 1;
                if turns == CREW_TURNS {
                    break;
                }
            }
        }
        Ok(since)
    }
}

fn edge(before: Option<PageMark>) -> (i64, String) {
    match before {
        Some(mark) => (mark.at, mark.id.to_string()),
        None => (i64::MAX, String::new()),
    }
}

fn parents_of(events: &[TraceEvent]) -> impl Iterator<Item = EventId> + '_ {
    let mut seen = HashSet::new();
    let parents = events.iter().filter_map(|event| event.parent_id);
    parents.filter(move |parent| seen.insert(*parent))
}

fn launches_in(events: &[TraceEvent]) -> Vec<EventId> {
    let launches = events.iter().filter(|event| is_launch(event));
    launches.map(|event| event.id).collect()
}

fn listed(ids: &[EventId]) -> Result<String, StoreError> {
    let ids: Vec<String> = ids.iter().map(EventId::to_string).collect();
    Ok(serde_json::to_string(&ids)?)
}
