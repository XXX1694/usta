mod class;
mod flow;
mod other;
mod sequence;
mod state;
mod text;

use crate::model::{Body, Drawing};

const LONGEST: usize = 20_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    pub line: usize,
    pub why: String,
}

impl Unread {
    fn at(line: &Line<'_>) -> Self {
        Self {
            line: line.number,
            why: format!("“{}” is not read yet", shortened(line.text)),
        }
    }

    fn all(why: &str) -> Self {
        Self {
            line: 0,
            why: why.to_owned(),
        }
    }
}

impl std::fmt::Display for Unread {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.line == 0 {
            formatter.write_str(&self.why)
        } else {
            write!(formatter, "line {}: {}", self.line, self.why)
        }
    }
}

fn shortened(text: &str) -> String {
    if text.chars().count() <= 40 {
        return text.to_owned();
    }
    text.chars().take(39).collect::<String>() + "…"
}

#[derive(Clone, Copy, Debug)]
struct Line<'a> {
    number: usize,
    text: &'a str,
    indent: usize,
}

type Read<T> = Result<T, Unread>;

pub fn read(source: &str) -> Read<Drawing> {
    if source.len() > LONGEST {
        return Err(Unread::all("the text is too long to draw"));
    }
    let (title, lines) = lines(source);
    let Some((first, rest)) = lines.split_first() else {
        return Err(Unread::all("there is nothing to draw"));
    };
    let (word, after) = first
        .text
        .split_once(char::is_whitespace)
        .unwrap_or((first.text, ""));
    let mut title = title;
    let body = match word.trim_end_matches(';') {
        "graph" | "flowchart" => Body::Diagram(flow::read(after, rest)?),
        "sequenceDiagram" => {
            let (named, sequence) = sequence::read(rest)?;
            title = title.or(named);
            Body::Sequence(sequence)
        }
        "stateDiagram" | "stateDiagram-v2" => Body::Diagram(state::read(rest)?),
        "classDiagram" | "classDiagram-v2" => Body::Diagram(class::read(rest)?),
        "erDiagram" => Body::Diagram(class::entities(rest)?),
        "mindmap" => Body::Diagram(other::mind(rest)?),
        "timeline" => {
            let (named, timeline) = other::timeline(rest)?;
            title = title.or(named);
            Body::Timeline(timeline)
        }
        "pie" => {
            let (named, chart) = other::pie(after, rest)?;
            title = title.or(named);
            Body::Chart(chart)
        }
        _ => {
            return Err(Unread {
                line: first.number,
                why: format!("a “{}” diagram is not drawn yet", shortened(word)),
            });
        }
    };
    if is_empty(&body) {
        return Err(Unread::all("there is nothing to draw"));
    }
    Ok(Drawing {
        title: title.unwrap_or_default(),
        says: String::new(),
        body,
    })
}

fn is_empty(body: &Body) -> bool {
    match body {
        Body::Diagram(diagram) => diagram.nodes.is_empty(),
        Body::Sequence(sequence) => sequence.actors.is_empty(),
        Body::Timeline(timeline) => timeline.moments.is_empty(),
        Body::Chart(chart) => chart.series.is_empty(),
        Body::Picture(_) => false,
    }
}

fn lines(source: &str) -> (Option<String>, Vec<Line<'_>>) {
    let mut title = None;
    let mut lines = Vec::new();
    let mut in_front = false;
    let mut described = false;
    for (ix, raw) in source.lines().enumerate() {
        let text = raw.trim();
        if text == "---" && (in_front || lines.is_empty()) {
            in_front = !in_front;
            continue;
        }
        if in_front {
            if let Some(named) = text.strip_prefix("title:") {
                title = Some(text::plain(named));
            }
            continue;
        }
        if described {
            described = !text.ends_with('}');
            continue;
        }
        if text.starts_with("accDescr") && text.ends_with('{') {
            described = true;
            continue;
        }
        let text = match text.find("%%") {
            Some(at) => text[..at].trim_end(),
            None => text,
        };
        if text.is_empty() || text.starts_with("accTitle") || text.starts_with("accDescr") {
            continue;
        }
        lines.push(Line {
            number: ix + 1,
            text,
            indent: raw.len() - raw.trim_start().len(),
        });
    }
    (title, lines)
}
