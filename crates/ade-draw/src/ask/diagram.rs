use std::collections::HashMap;

use serde_json::Value;

use super::fields::{Fields, one_line, words};
use crate::model::{
    Actor, Body, Diagram, Direction, Edge, Frame, Heads, Kind, Look, Moment, Node, Sequence, Step,
    Style, Timeline,
};

const NODES: usize = 60;
const EDGES: usize = 120;
const EASY: usize = 14;
const LONGEST: usize = 160;
const LINES: usize = 24;

struct Read {
    ids: HashMap<String, usize>,
    nodes: Vec<Node>,
    whens: Vec<String>,
    groups: Vec<Frame>,
}

pub(super) fn read(fields: &Fields<'_>, notes: &mut Vec<String>) -> Result<Body, String> {
    let style = fields.word(&["kind", "type"]);
    let read = nodes(fields)?;
    let edges = fields.list(&["edges", "links", "messages"])?;
    if edges.len() > EDGES {
        return Err(format!(
            "{} edges are too many to read: at most {EDGES}.",
            edges.len()
        ));
    }
    if style == "timeline" {
        return Ok(Body::Timeline(timeline(read)));
    }
    if style == "sequence" {
        return sequence(&read, &edges);
    }
    let drawn: Vec<Edge> = edges
        .iter()
        .enumerate()
        .map(|(ix, edge)| edge_of(&read, ix, edge).map(|(edge, _)| edge))
        .collect::<Result<_, _>>()?;
    let count = read.nodes.len();
    if count > EASY {
        notes.push(format!(
            "{count} nodes are a lot for one look: next time group them or make two drawings."
        ));
    }
    Ok(Body::Diagram(Diagram {
        style: match style.as_str() {
            "architecture" => Style::Architecture,
            "states" | "state" => Style::States,
            "tree" | "hierarchy" => Style::Tree,
            "classes" | "class" => Style::Classes,
            "" | "flow" | "flowchart" => Style::Flow,
            other => {
                return Err(format!(
                    "There is no kind “{other}”. Take architecture, flow, sequence, tree, states, \
                     classes or timeline."
                ));
            }
        },
        direction: match fields.word(&["direction"]).as_str() {
            "down" | "TB" | "TD" => Some(Direction::Down),
            "right" | "LR" => Some(Direction::Right),
            _ => None,
        },
        nodes: read.nodes,
        edges: drawn,
        groups: read.groups,
    }))
}

fn nodes(fields: &Fields<'_>) -> Result<Read, String> {
    let list = fields.list(&["nodes", "actors", "events"])?;
    if list.is_empty() {
        return Err("Pass nodes: a list of {id, name}.".to_owned());
    }
    if list.len() > NODES {
        return Err(format!(
            "{} nodes are too many for one drawing: at most {NODES}. Split it into several.",
            list.len()
        ));
    }
    let (mut groups, mut group_ids) = groups(fields)?;
    let mut read = Read {
        ids: HashMap::new(),
        nodes: Vec::new(),
        whens: Vec::new(),
        groups: Vec::new(),
    };
    for (ix, value) in list.iter().enumerate() {
        let node = node_of(value, &mut groups, &mut group_ids)?;
        let ids = match Fields::within(value) {
            Some(fields) => [fields.word(&["id"]), fields.word(&["name", "label"])],
            None => [words(value), String::new()],
        };
        if node.name.is_empty() && node.look == Look::Plain {
            return Err(format!("Node {} has no name.", ix + 1));
        }
        for id in ids.into_iter().filter(|id| !id.is_empty()) {
            read.ids.entry(id).or_insert(ix);
        }
        let when = Fields::within(value).map(|fields| fields.word(&["when", "date", "time"]));
        read.whens.push(when.unwrap_or_default());
        read.nodes.push(node);
    }
    read.groups = groups;
    Ok(read)
}

type Groups = (Vec<Frame>, HashMap<String, usize>);

fn groups(fields: &Fields<'_>) -> Result<Groups, String> {
    let list = fields.list(&["groups"])?;
    let mut groups = Vec::new();
    let mut ids = HashMap::new();
    let mut parents = Vec::new();
    for value in &list {
        let (id, name, parent) = match Fields::within(value) {
            Some(fields) => {
                let name = fields.word(&["name", "title", "label"]);
                (
                    fields.word(&["id"]),
                    name,
                    fields.word(&["parent", "group"]),
                )
            }
            None => (words(value), words(value), String::new()),
        };
        let name = if name.is_empty() { id.clone() } else { name };
        for id in [id, name.clone()] {
            ids.entry(id).or_insert(groups.len());
        }
        parents.push(parent);
        groups.push(Frame { name, parent: None });
    }
    for (ix, parent) in parents.iter().enumerate() {
        let Some(parent) = ids.get(parent).copied().filter(|_| !parent.is_empty()) else {
            continue;
        };
        if !is_under(&groups, parent, ix) {
            groups[ix].parent = Some(parent);
        }
    }
    Ok((groups, ids))
}

fn is_under(groups: &[Frame], mut at: usize, top: usize) -> bool {
    loop {
        if at == top {
            return true;
        }
        match groups[at].parent {
            Some(parent) => at = parent,
            None => return false,
        }
    }
}

fn node_of(
    value: &Value,
    groups: &mut Vec<Frame>,
    ids: &mut HashMap<String, usize>,
) -> Result<Node, String> {
    let Some(fields) = Fields::within(value) else {
        return Ok(Node {
            name: words(value),
            ..Node::default()
        });
    };
    let mut name = fields.line(&["name", "label", "title"], LONGEST)?;
    if name.is_empty() {
        name = fields.line(&["id"], LONGEST)?;
    }
    let group = fields.word(&["group"]);
    let group = (!group.is_empty()).then(|| {
        *ids.entry(group.clone()).or_insert_with(|| {
            groups.push(Frame {
                name: group,
                parent: None,
            });
            groups.len() - 1
        })
    });
    let kind = fields.word(&["kind", "type"]);
    let look = match kind.as_str() {
        "start" => Look::Start,
        "end" => Look::End,
        "choice" | "decision" => Look::Choice,
        "state" => Look::Round,
        _ => Look::Plain,
    };
    let lines = fields.list(&["lines", "fields", "members"])?;
    if lines.len() > LINES {
        return Err(format!("{name} has over {LINES} lines."));
    }
    let path = fields.word(&["path", "file"]);
    Ok(Node {
        name: if matches!(look, Look::Start | Look::End) {
            String::new()
        } else {
            name
        },
        note: fields.line(&["note", "about", "description"], LONGEST * 2)?,
        kind: kind_of(&kind),
        path: (!path.is_empty()).then_some(path),
        group,
        lines: lines.iter().map(words).collect(),
        look,
        matters: fields.is_on(&["accent", "matters", "highlight"]),
    })
}

pub(super) fn kind_of(word: &str) -> Option<Kind> {
    Some(match word.to_lowercase().as_str() {
        "service" | "server" | "process" | "worker" => Kind::Service,
        "database" | "db" | "store" | "storage" | "cache" => Kind::Database,
        "queue" | "bus" | "stream" => Kind::Queue,
        "file" | "document" | "folder" => Kind::File,
        "person" | "user" | "actor" => Kind::Person,
        "device" | "phone" | "client" => Kind::Device,
        "outside" | "external" | "cloud" | "web" | "outside service" => Kind::Outside,
        "code" | "module" | "crate" | "package" | "function" | "library" => Kind::Code,
        _ => return None,
    })
}

fn edge_of(read: &Read, ix: usize, value: &Value) -> Result<(Edge, bool), String> {
    let place = ix + 1;
    let Some(fields) = Fields::within(value) else {
        return Err(format!("Edge {place} must be {{from, to, label}}."));
    };
    let end = |names: &[&str]| {
        let id = fields.word(names);
        read.ids.get(&id).copied().ok_or_else(|| {
            if id.is_empty() {
                format!("Edge {place} has no {}.", names[0])
            } else {
                format!("Edge {place} names “{id}”, and no node has this id.")
            }
        })
    };
    let style = fields.word(&["style"]);
    let is_reply = fields.is_on(&["reply", "response"]);
    let edge = Edge {
        from: end(&["from", "source"])?,
        to: end(&["to", "target"])?,
        label: fields.line(&["label", "text", "message"], LONGEST)?,
        dashed: is_reply || matches!(style.as_str(), "dashed" | "dotted"),
        heads: if fields.is_on(&["both"]) {
            Heads::Both
        } else if fields.word(&["arrow"]) == "none" {
            Heads::Neither
        } else {
            Heads::End
        },
        matters: fields.is_on(&["accent", "matters", "highlight"]),
    };
    Ok((edge, is_reply))
}

fn sequence(read: &Read, edges: &[Value]) -> Result<Body, String> {
    if edges.is_empty() {
        return Err("A sequence needs its messages as edges, in the order of time.".to_owned());
    }
    let mut steps = Vec::with_capacity(edges.len());
    for (ix, value) in edges.iter().enumerate() {
        let (edge, reply) = edge_of(read, ix, value)?;
        steps.push(Step::Message {
            from: edge.from,
            to: edge.to,
            text: one_line(&edge.label),
            reply: reply || edge.dashed,
            matters: edge.matters,
        });
    }
    let actors = read.nodes.iter().map(|node| Actor {
        name: node.name.clone(),
        kind: node.kind,
    });
    Ok(Body::Sequence(Sequence {
        actors: actors.collect(),
        steps,
    }))
}

fn timeline(read: Read) -> Timeline {
    let groups = read.groups;
    let moments = read
        .nodes
        .into_iter()
        .zip(read.whens)
        .map(|(node, when)| Moment {
            when,
            name: node.name,
            note: node.note,
            section: node
                .group
                .map_or(String::new(), |at| groups[at].name.clone()),
            matters: node.matters,
        });
    Timeline {
        moments: moments.collect(),
    }
}
