use std::collections::HashMap;

use super::flow::direction;
use super::text::{after_word, is_id, plain, quoted};
use super::{Line, Read, Unread};
use crate::model::{Diagram, Edge, Frame, Heads, Kind, Node, Style};

struct Tie {
    mark: &'static str,
    word: &'static str,
    heads: Heads,
    dashed: bool,
}

const fn tie(mark: &'static str, word: &'static str, heads: Heads, dashed: bool) -> Tie {
    Tie {
        mark,
        word,
        heads,
        dashed,
    }
}

const TIES: [Tie; 14] = [
    tie("<|--", "extends", Heads::Start, false),
    tie("--|>", "extends", Heads::End, false),
    tie("<|..", "implements", Heads::Start, true),
    tie("..|>", "implements", Heads::End, true),
    tie("*--", "owns", Heads::End, false),
    tie("--*", "part of", Heads::End, false),
    tie("o--", "has", Heads::End, false),
    tie("--o", "in", Heads::End, false),
    tie("<--", "", Heads::Start, false),
    tie("-->", "", Heads::End, false),
    tie("<..", "", Heads::Start, true),
    tie("..>", "", Heads::End, true),
    tie("--", "", Heads::Neither, false),
    tie("..", "", Heads::Neither, true),
];
const IGNORED: [&str; 7] = [
    "classDef", "cssClass", "style", "click", "link", "callback", "note",
];

#[derive(Default)]
struct Reader {
    diagram: Diagram,
    nodes: HashMap<String, usize>,
    group: Option<usize>,
    inside: Option<usize>,
}

pub(super) fn read(lines: &[Line<'_>]) -> Read<Diagram> {
    let mut reader = Reader::default();
    reader.diagram.style = Style::Classes;
    for line in lines {
        let text = line.text.trim_end_matches(';').trim();
        reader.line(text).ok_or_else(|| Unread::at(line))?;
    }
    if reader.inside.is_some() || reader.group.is_some() {
        return Err(Unread::all("the diagram is not finished"));
    }
    Ok(reader.diagram)
}

impl Reader {
    fn line(&mut self, text: &str) -> Option<()> {
        if let Some(at) = self.inside {
            if text == "}" {
                self.inside = None;
            } else {
                self.member(at, text);
            }
            return Some(());
        }
        if text == "}" {
            return self.group.take().map(|_| ());
        }
        if IGNORED.iter().any(|word| after_word(text, word).is_some()) {
            return Some(());
        }
        if let Some(way) = after_word(text, "direction") {
            self.diagram.direction = direction(way);
            return Some(());
        }
        if let Some(rest) = after_word(text, "namespace") {
            let name = rest.strip_suffix('{')?.trim();
            self.group = Some(self.diagram.groups.len());
            self.diagram.groups.push(Frame {
                name: name.to_owned(),
                parent: None,
            });
            return Some(());
        }
        if let Some(rest) = after_word(text, "class") {
            return self.class(rest);
        }
        if let Some(rest) = text.strip_prefix("<<") {
            let (mark, id) = rest.split_once(">>")?;
            let at = self.node(id.trim())?;
            self.diagram.nodes[at].note = mark.trim().to_owned();
            return Some(());
        }
        if let Some(()) = self.relation(text) {
            return Some(());
        }
        let (id, member) = text.split_once(':')?;
        let at = self.node(id.trim())?;
        self.member(at, member.trim());
        Some(())
    }

    fn class(&mut self, rest: &str) -> Option<()> {
        let (rest, opens) = match rest.strip_suffix('{') {
            Some(rest) => (rest.trim(), true),
            None => (rest.strip_suffix("{}").unwrap_or(rest).trim(), false),
        };
        let (id, label) = match rest.split_once('[') {
            Some((id, label)) => (id, Some(plain(label.trim_end_matches(']')))),
            None => (rest, None),
        };
        let at = self.node(id.trim())?;
        if let Some(label) = label {
            self.diagram.nodes[at].name = label;
        }
        if self.group.is_some() {
            self.diagram.nodes[at].group = self.group;
        }
        if opens {
            self.inside = Some(at);
        }
        Some(())
    }

    fn member(&mut self, at: usize, text: &str) {
        let node = &mut self.diagram.nodes[at];
        if let Some(mark) = text.strip_prefix("<<") {
            node.note = mark.trim_end_matches(">>").trim().to_owned();
        } else if !text.is_empty() {
            node.lines.push(generic(text));
        }
    }

    fn node(&mut self, id: &str) -> Option<usize> {
        let id = id
            .split(":::")
            .next()
            .unwrap_or(id)
            .trim()
            .trim_matches('`');
        let bare = id.split('~').next().unwrap_or(id);
        if bare.is_empty() || !bare.chars().all(|it| is_id(it) || "-.".contains(it)) {
            return None;
        }
        if let Some(at) = self.nodes.get(bare) {
            return Some(*at);
        }
        let at = self.diagram.nodes.len();
        self.nodes.insert(bare.to_owned(), at);
        self.diagram.nodes.push(Node {
            name: generic(id),
            group: self.group,
            ..Node::default()
        });
        Some(at)
    }

    fn relation(&mut self, text: &str) -> Option<()> {
        let (ends, label) = match text.split_once(" : ") {
            Some((ends, label)) => (ends, plain(label)),
            None => (text, String::new()),
        };
        let (at, tie) = TIES
            .iter()
            .filter_map(|tie| Some((ends.find(tie.mark)?, tie)))
            .min_by_key(|(at, tie)| (*at, std::cmp::Reverse(tie.mark.len())))?;
        let (left, right) = (ends[..at].trim(), ends[at + tie.mark.len()..].trim());
        let (from, few) = match left.split_once('"') {
            Some((id, many)) => (id.trim(), many.trim_end_matches('"').trim()),
            None => (left, ""),
        };
        let (many, to) = quoted(right).unwrap_or(("", right));
        let (from, to) = (self.node(from)?, self.node(to)?);
        let counts = match (few, many) {
            ("", "") => String::new(),
            ("", many) => many.to_owned(),
            (few, "") => few.to_owned(),
            (few, many) => format!("{few} : {many}"),
        };
        let said = if label.is_empty() {
            tie.word.to_owned()
        } else {
            label
        };
        let label = [said, counts]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        self.diagram.edges.push(Edge {
            from,
            to,
            label,
            dashed: tie.dashed,
            heads: tie.heads,
            matters: false,
        });
        Some(())
    }
}

fn generic(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut opens = true;
    for letter in text.chars() {
        if letter == '~' {
            out.push(if opens { '<' } else { '>' });
            opens = !opens;
        } else {
            out.push(letter);
        }
    }
    out
}

const MANY: [(&str, &str); 8] = [
    ("||", "1"),
    ("|o", "0..1"),
    ("o|", "0..1"),
    ("}|", "1..n"),
    ("|{", "1..n"),
    ("}o", "0..n"),
    ("o{", "0..n"),
    ("one", "1"),
];

pub(super) fn entities(lines: &[Line<'_>]) -> Read<Diagram> {
    let mut reader = Reader::default();
    reader.diagram.style = Style::Classes;
    for line in lines {
        reader
            .entity(line.text.trim_end_matches(';').trim())
            .ok_or_else(|| Unread::at(line))?;
    }
    if reader.inside.is_some() {
        return Err(Unread::all("the diagram is not finished"));
    }
    for node in &mut reader.diagram.nodes {
        node.kind = Some(Kind::Database);
    }
    Ok(reader.diagram)
}

impl Reader {
    fn entity(&mut self, text: &str) -> Option<()> {
        if self.inside.is_some() || text == "}" {
            return self.line(text);
        }
        if let Some(way) = after_word(text, "direction") {
            self.diagram.direction = direction(way);
            return Some(());
        }
        if let Some(name) = text.strip_suffix('{') {
            return self.class(&format!("{name} {{"));
        }
        let (ends, label) = text.split_once(':').unwrap_or((text, ""));
        let Some((at, dashed)) = ends
            .find("--")
            .map(|at| (at, false))
            .or_else(|| ends.find("..").map(|at| (at, true)))
        else {
            return self.class(text);
        };
        let (left, right) = (ends[..at].trim_end(), ends[at + 2..].trim_start());
        if left.len() < 2 || right.len() < 2 {
            return None;
        }
        let (from, few) = left.split_at_checked(left.len() - 2)?;
        let (many, to) = right.split_at_checked(2)?;
        let count = |mark: &str| {
            MANY.iter()
                .find(|(known, _)| *known == mark)
                .map(|(_, it)| *it)
        };
        let counts = format!("{} : {}", count(few)?, count(many)?);
        let label = plain(label);
        let label = if label.is_empty() {
            counts
        } else {
            format!("{label}, {counts}")
        };
        let (from, to) = (self.node(from.trim())?, self.node(to.trim())?);
        self.diagram.edges.push(Edge {
            from,
            to,
            label,
            dashed,
            heads: Heads::Neither,
            matters: false,
        });
        Some(())
    }
}
