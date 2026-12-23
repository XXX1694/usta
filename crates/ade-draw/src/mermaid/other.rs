use super::text::{after_word, named, plain, quoted};
use super::{Line, Read, Unread};
use crate::model::{Chart, Diagram, Edge, Form, Moment, Node, Series, Style, Timeline};

pub(super) fn pie(first: &str, lines: &[Line<'_>]) -> Read<(Option<String>, Chart)> {
    let first = after_word(first.trim(), "showData").unwrap_or(first.trim());
    let mut title = after_word(first, "title").map(plain);
    let mut chart = Chart {
        form: Form::Share,
        ..Chart::default()
    };
    let mut values = Vec::new();
    for line in lines {
        if let Some(named) = after_word(line.text, "title") {
            title = Some(plain(named));
            continue;
        }
        if line.text == "showData" {
            continue;
        }
        let found = quoted(line.text).and_then(|(name, rest)| {
            let value: f64 = rest.strip_prefix(':')?.trim().parse().ok()?;
            (value.is_finite() && value >= 0.0).then(|| (plain(name), value))
        });
        let (name, value) = found.ok_or_else(|| Unread::at(line))?;
        chart.labels.push(name);
        values.push(Some(value));
    }
    if !values.is_empty() {
        chart.series.push(Series {
            values,
            ..Series::default()
        });
    }
    Ok((title, chart))
}

pub(super) fn timeline(lines: &[Line<'_>]) -> Read<(Option<String>, Timeline)> {
    let mut title = None;
    let mut section = String::new();
    let mut timeline = Timeline::default();
    for line in lines {
        if let Some(named) = after_word(line.text, "title") {
            title = Some(plain(named));
            continue;
        }
        if let Some(named) = after_word(line.text, "section") {
            section = plain(named);
            continue;
        }
        let mut parts = line
            .text
            .split(" : ")
            .map(|part| plain(part.trim_matches(':')));
        let when = parts.next().unwrap_or_default();
        let mut events = parts.filter(|part| !part.is_empty());
        if when.is_empty() {
            let last = timeline
                .moments
                .last_mut()
                .ok_or_else(|| Unread::at(line))?;
            let more = events.collect::<Vec<_>>().join(", ");
            last.note = if last.note.is_empty() {
                more
            } else {
                format!("{}, {more}", last.note)
            };
            continue;
        }
        let (when, name) = match events.next() {
            Some(name) => (when, name),
            None => (String::new(), when),
        };
        timeline.moments.push(Moment {
            when,
            name,
            note: events.collect::<Vec<_>>().join(", "),
            section: section.clone(),
            matters: false,
        });
    }
    Ok((title, timeline))
}

pub(super) fn mind(lines: &[Line<'_>]) -> Read<Diagram> {
    let mut diagram = Diagram {
        style: Style::Tree,
        ..Diagram::default()
    };
    let mut above: Vec<(usize, usize)> = Vec::new();
    for line in lines {
        if line.text.starts_with("::") {
            continue;
        }
        let bare = line.text.split(":::").next().unwrap_or(line.text).trim();
        let inner = match bare.find(['[', '(', '{', ')']) {
            Some(at) => bare[at..].trim_matches(|it| "[](){}".contains(it)),
            None => bare,
        };
        let (name, note) = named(inner);
        if name.is_empty() {
            return Err(Unread::at(line));
        }
        above.retain(|(indent, _)| *indent < line.indent);
        let node = diagram.nodes.len();
        if let Some((_, parent)) = above.last() {
            diagram.edges.push(Edge {
                from: *parent,
                to: node,
                ..Edge::default()
            });
        } else if node > 0 {
            return Err(Unread::at(line));
        }
        above.push((line.indent, node));
        diagram.nodes.push(Node {
            name,
            note,
            ..Node::default()
        });
    }
    Ok(diagram)
}
