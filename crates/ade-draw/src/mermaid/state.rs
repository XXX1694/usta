use std::collections::HashMap;

use super::flow::direction;
use super::text::{after_word, is_id, plain, quoted};
use super::{Line, Read, Unread};
use crate::model::{Diagram, Edge, Frame, Look, Node, Style};

const EDGE: &str = "[*]";
const IGNORED: [&str; 5] = ["classDef", "class", "style", "hide", "scale"];

#[derive(Default)]
struct Reader {
    diagram: Diagram,
    nodes: HashMap<String, usize>,
    groups: HashMap<String, usize>,
    open: Vec<usize>,
    loose: Vec<(String, String, String)>,
    noting: Option<(String, Vec<String>)>,
}

pub(super) fn read(lines: &[Line<'_>]) -> Read<Diagram> {
    let mut reader = Reader::default();
    reader.diagram.style = Style::States;
    for line in lines {
        let text = line.text.trim_end_matches(';').trim();
        reader.line(text).ok_or_else(|| Unread::at(line))?;
    }
    if reader.noting.is_some() || !reader.open.is_empty() {
        return Err(Unread::all("the diagram is not finished"));
    }
    reader.finish();
    Ok(reader.diagram)
}

impl Reader {
    fn line(&mut self, text: &str) -> Option<()> {
        if self.noting.is_some() {
            if text == "end note" {
                let (id, words) = self.noting.take()?;
                self.note(&id, &words.join(" "));
            } else if let Some((_, words)) = &mut self.noting {
                words.push(plain(text));
            }
            return Some(());
        }
        if text == "}" {
            return self.open.pop().map(|_| ());
        }
        if text == "--" || IGNORED.iter().any(|word| after_word(text, word).is_some()) {
            return Some(());
        }
        if let Some(way) = after_word(text, "direction") {
            if self.open.is_empty() {
                self.diagram.direction = direction(way);
            }
            return Some(());
        }
        if let Some(rest) = after_word(text, "note") {
            return self.opened_note(rest);
        }
        if let Some(rest) = after_word(text, "state") {
            return self.state(rest);
        }
        if let Some((from, rest)) = text.split_once("-->") {
            let (to, label) = rest.split_once(':').unwrap_or((rest, ""));
            let from = self.end(from.trim(), Look::Start)?;
            let to = self.end(to.trim(), Look::End)?;
            self.loose.push((from, to, plain(label)));
            return Some(());
        }
        let (id, about) = text.split_once(':').unwrap_or((text, ""));
        let at = self.node(id.trim())?;
        let about = plain(about);
        if !about.is_empty() {
            self.describe(at, about);
        }
        Some(())
    }

    fn describe(&mut self, at: usize, about: String) {
        let node = &mut self.diagram.nodes[at];
        if node.note.is_empty() {
            node.note = about;
        } else {
            node.note = format!("{}, {about}", node.note);
        }
    }

    fn opened_note(&mut self, rest: &str) -> Option<()> {
        let rest = ["right of", "left of", "over"]
            .iter()
            .find_map(|place| after_word(rest, place))?;
        match rest.split_once(':') {
            Some((id, words)) => self.note(id.trim(), &plain(words)),
            None => self.noting = Some((rest.to_owned(), Vec::new())),
        }
        Some(())
    }

    fn note(&mut self, id: &str, words: &str) {
        if let Some(at) = self.nodes.get(id).copied() {
            self.describe(at, words.to_owned());
        }
    }

    fn state(&mut self, rest: &str) -> Option<()> {
        let (rest, opens) = match rest.strip_suffix('{') {
            Some(rest) => (rest.trim(), true),
            None => (rest, false),
        };
        let (id, name) = match quoted(rest) {
            Some((name, after)) => {
                let id = after_word(after, "as").unwrap_or(name);
                (id.to_owned(), plain(name))
            }
            None => (rest.to_owned(), rest.to_owned()),
        };
        if opens {
            let group = self.diagram.groups.len();
            self.diagram.groups.push(Frame {
                name,
                parent: self.open.last().copied(),
            });
            self.groups.insert(id, group);
            self.open.push(group);
            return Some(());
        }
        if let Some((id, mark)) = id.split_once("<<") {
            let look = match mark.trim_end_matches(">>").trim() {
                "choice" => Look::Choice,
                "fork" | "join" => Look::Start,
                _ => return None,
            };
            let at = self.node(id.trim())?;
            self.diagram.nodes[at].look = look;
            if look == Look::Start {
                self.diagram.nodes[at].name = String::new();
            }
            return Some(());
        }
        let at = self.node(&id)?;
        self.diagram.nodes[at].name = name;
        Some(())
    }

    fn end(&mut self, id: &str, look: Look) -> Option<String> {
        if id != EDGE {
            if !self.groups.contains_key(id) {
                self.node(id)?;
            }
            return Some(id.to_owned());
        }
        let place = self.open.last().map_or(String::new(), usize::to_string);
        let key = format!("{EDGE}{place}{look:?}");
        if !self.nodes.contains_key(&key) {
            self.nodes.insert(key.clone(), self.diagram.nodes.len());
            self.diagram.nodes.push(Node {
                look,
                group: self.open.last().copied(),
                ..Node::default()
            });
        }
        Some(key)
    }

    fn node(&mut self, id: &str) -> Option<usize> {
        let id = id.split(":::").next().unwrap_or(id).trim();
        if id.is_empty() || !id.chars().all(|it| is_id(it) || "-.".contains(it)) {
            return None;
        }
        if let Some(at) = self.nodes.get(id) {
            return Some(*at);
        }
        let at = self.diagram.nodes.len();
        self.nodes.insert(id.to_owned(), at);
        self.diagram.nodes.push(Node {
            name: id.to_owned(),
            look: Look::Round,
            group: self.open.last().copied(),
            ..Node::default()
        });
        Some(at)
    }

    fn finish(&mut self) {
        for (from, to, label) in std::mem::take(&mut self.loose) {
            let (Some(from), Some(to)) = (self.found(&from, false), self.found(&to, true)) else {
                continue;
            };
            self.diagram.edges.push(Edge {
                from,
                to,
                label,
                ..Edge::default()
            });
        }
    }

    fn found(&self, id: &str, first: bool) -> Option<usize> {
        let Some(group) = self.groups.get(id) else {
            return self.nodes.get(id).copied();
        };
        let nodes = &self.diagram.nodes;
        let wanted = if first { Look::Start } else { Look::End };
        let mut inside = (0..nodes.len()).filter(|at| nodes[*at].group == Some(*group));
        let marked = inside.clone().find(|at| nodes[*at].look == wanted);
        marked.or_else(|| {
            if first {
                inside.next()
            } else {
                inside.next_back()
            }
        })
    }
}
