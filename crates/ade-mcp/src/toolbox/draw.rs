use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

use ade_bridge::Asked;
use ade_core::{EventId, SessionId, Stage, TraceEvent, TraceKind, TracePayload};
use ade_draw::ask::{self, Wish};
use ade_draw::picture::{Judged, Refusal, Seen};
use ade_draw::{Body, Drawing, Picture};

use super::Toolbox;
use crate::drawing::is_drawing;
use crate::reply::Reply;

const AGENT: &str = "usta";
const NO_FOLDER: &str = "Usta does not know the project folder of this session.";
const OUTSIDE: &str = "Only files inside the project can be drawn.";
const HEAVIEST: u64 = 2 * 1024 * 1024;
const LIGHT: &str = "light strokes and fills, for example #ededed, #9b9b9b and #2ddcc8";
const AGAIN: &str = "Correct the SVG and call the tool again.";

type Judge = Box<dyn Fn(&Picture) -> Result<Judged, Refusal> + Send + Sync>;

#[derive(Default)]
pub(super) struct Drawn {
    known: Mutex<HashSet<(SessionId, String)>>,
    judge: OnceLock<Judge>,
}

impl Toolbox {
    pub fn judges_pictures(
        &self,
        judge: impl Fn(&Picture) -> Result<Judged, Refusal> + Send + Sync + 'static,
    ) {
        let _ = self.shared.drawn.judge.set(Box::new(judge));
    }
}

fn dark() -> String {
    format!("Most of it is dark, and the page is black: draw it again with {LIGHT}.")
}

impl Drawn {
    fn settles(&self, wish: &mut Wish) -> Result<(), String> {
        let Body::Picture(picture) = &mut wish.drawing.body else {
            return Ok(());
        };
        let Some(judge) = self.judge.get() else {
            wish.notes.extend(wish.is_dark.then(dark));
            return Ok(());
        };
        let Judged {
            sight,
            lit,
            is_black_in_parts,
        } = match judge(picture) {
            Ok(judged) => judged,
            Err(Refusal { why, passes: true }) => {
                return Err(format!(
                    "Not drawn, the user sees nothing: {}. Call the tool again in a minute.",
                    why.trim_end_matches('.')
                ));
            }
            Err(Refusal { why, .. }) => {
                return Err(format!(
                    "Not drawn, the user sees nothing: the renderer refuses this picture. It \
                     says: {}. {AGAIN}",
                    why.trim_end_matches('.')
                ));
            }
        };
        if sight.seen() == Seen::Nothing {
            return Err(format!(
                "Not drawn, the user sees nothing: nothing of this picture is painted. Every \
                 shape is empty, transparent or outside the viewBox. {AGAIN}"
            ));
        }
        match lit {
            Some(lit) => {
                *picture = lit;
                wish.notes.push(format!(
                    "The <svg> names an ink as dark as the page, which is black, so what takes \
                     its ink from there is drawn in the ink of the page, #ededed. Name {LIGHT}."
                ));
                Ok(())
            }
            None if sight.seen() == Seen::Hardly => Err(format!(
                "Not drawn, the user sees nothing: nearly all of this picture is the colour of \
                 the page, which is black. Draw it again with {LIGHT}."
            )),
            None => {
                wish.notes.extend(is_black_in_parts.then(|| {
                    format!(
                        "Part of it cannot be seen, because it takes its ink from the <svg>, \
                         which names one as dark as the page: if that was not meant, draw it \
                         again with {LIGHT} there."
                    )
                }));
                Ok(())
            }
        }
    }

    fn is_new(&self, session: SessionId, key: &str) -> bool {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        known.insert((session, key.to_owned()))
    }
}

pub(super) fn answer(toolbox: &Toolbox, asked: &Asked) -> Option<Reply> {
    if !is_drawing(&asked.tool) {
        return None;
    }
    let folder = toolbox.folder(asked.session);
    let files = |path: &str| within(folder.as_deref(), path);
    let mut wish = match ask::read(&asked.tool, &asked.arguments, &files) {
        Ok(wish) => wish,
        Err(why) => return Some(Reply::refused(why)),
    };
    if let Err(why) = toolbox.shared.drawn.settles(&mut wish) {
        return Some(Reply::refused(why));
    }
    Some(show(toolbox, asked.session, wish))
}

fn within(folder: Option<&Path>, path: &str) -> Result<String, String> {
    let root = folder.ok_or(NO_FOLDER)?;
    let root = root.canonicalize().map_err(|_| NO_FOLDER)?;
    let wanted: PathBuf = root.join(path);
    let missing = || format!("There is no file {path} in the project.");
    let wanted = wanted.canonicalize().map_err(|_| missing())?;
    if !wanted.starts_with(&root) {
        return Err(OUTSIDE.to_owned());
    }
    let about = fs::metadata(&wanted).map_err(|_| missing())?;
    if !about.is_file() {
        return Err(missing());
    }
    if about.len() > HEAVIEST {
        return Err(format!("{path} is over 2 MB: sum it up first."));
    }
    let bytes = fs::read(&wanted).map_err(|error| format!("{path}: {error}"))?;
    String::from_utf8(bytes).map_err(|_| format!("{path} is not a text file."))
}

fn show(toolbox: &Toolbox, session: SessionId, wish: Wish) -> Reply {
    let Wish {
        key,
        drawing,
        notes,
        ..
    } = wish;
    let Ok(value) = serde_json::to_value(&drawing) else {
        return Reply::refused("The drawing could not be kept.");
    };
    let id = EventId::derived(session, &key);
    let is_new = toolbox.shared.drawn.is_new(session, &key);
    let event = |payload: TracePayload| {
        let title = drawing.title.clone();
        TraceEvent::new(session, Stage::Direct, AGENT, TraceKind::Drawing, title)
            .with_payload(payload)
            .finished()
    };
    let bus = &toolbox.shared.bus;
    let told = TracePayload::Drawing {
        key: key.clone(),
        drawing: value,
    };
    bus.publish_trace(event(told).with_id(id));
    if !is_new {
        bus.publish_trace(event(TracePayload::Redrawn { drawing: id }));
    }
    let place = if is_new {
        format!("Drawn: the user sees it now. Its id is {key}.")
    } else {
        format!("Changed: {key} stands where it was, with a line in the chat that leads to it.")
    };
    let mut said = vec![place];
    said.extend(size_of(&drawing));
    said.extend(notes);
    Reply::ok(said.join(" "))
}

fn size_of(drawing: &Drawing) -> Option<String> {
    let count = |count: usize, one: &str, many: &str| {
        format!("{count} {}", if count == 1 { one } else { many })
    };
    Some(match &drawing.body {
        Body::Diagram(diagram) => format!(
            "{}, {}.",
            count(diagram.nodes.len(), "node", "nodes"),
            count(diagram.edges.len(), "edge", "edges")
        ),
        Body::Sequence(sequence) => format!(
            "{}, {}.",
            count(sequence.actors.len(), "actor", "actors"),
            count(sequence.steps.len(), "message", "messages")
        ),
        Body::Chart(chart) => format!(
            "{}, {}.",
            count(chart.series.len(), "series", "series"),
            count(chart.count(), "point", "points")
        ),
        Body::Timeline(_) | Body::Picture(_) => return None,
    })
}
