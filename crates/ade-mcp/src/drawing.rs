use ade_draw::ask::{CHART, DIAGRAM, PICTURE, TOOLS};
use serde_json::{Value, json};

use crate::catalog::Entry;

pub const INSTRUCTIONS: &str = "Drawing: you can draw in the chat, and the user sees it at once in \
Usta's own look. Use draw_diagram for how something is built, flows or happens step by step, \
draw_chart for numbers over time or side by side, draw_picture (SVG) only for what these two \
cannot show. Draw when structure, order or proportion is the point; when one sentence is enough, \
write the sentence. Say what is connected with what, never coordinates, colours or sizes. To \
change a drawing call the tool again with the same id. Then add two or three sentences of your \
own, and never repeat the drawing as a list or as ASCII art.";

pub fn is_drawing(tool: &str) -> bool {
    TOOLS.contains(&tool)
}

pub fn allowed(server: &str) -> String {
    let named: Vec<String> = TOOLS
        .iter()
        .map(|tool| format!("mcp__{server}__{tool}"))
        .collect();
    named.join(",")
}

fn text(about: &str) -> Value {
    json!({ "type": "string", "description": about })
}

fn yes(about: &str) -> Value {
    json!({ "type": "boolean", "description": about })
}

fn heading(mut own: Value) -> Value {
    own["id"] = text(
        "A short name such as architecture. The same id changes the drawing that stands there.",
    );
    own["title"] = text("What it shows, in the user's language, at most 60 characters.");
    own["caption"] = text("One sentence under the drawing that says what one should see in it.");
    own
}

pub fn entries() -> Vec<Entry> {
    vec![
        Entry {
            name: DIAGRAM,
            about: "Draw a diagram in the chat: architecture, flow, sequence, tree, states, \
                    classes or timeline. You say the nodes and what is connected with what, Usta \
                    lays it out. Keep it to one look: at most about 14 nodes, names of one to \
                    three words, a note only where the name is not enough, labels of one or two \
                    words and only on edges that need them. More than that: group nodes, or make \
                    several drawings, first the whole, then a part. Give nodes that belong \
                    together a group. Draw every edge in the direction in which data or control \
                    goes. For a sequence the nodes are the actors and the edges are the messages \
                    in the order of time; for a timeline the nodes are the events with when. \
                    Take names and paths from the code you have read, never invent them.",
            input: json!({
                "type": "object",
                "properties": heading(json!({
                    "kind": {
                        "type": "string",
                        "enum": [
                            "architecture", "flow", "sequence", "tree", "states", "classes",
                            "timeline"
                        ],
                    },
                    "nodes": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "id": text("Used by edges."),
                                "name": text("One to three words."),
                                "note": text("At most six words under the name."),
                                "kind": {
                                    "type": "string",
                                    "enum": [
                                        "service", "database", "queue", "file", "person",
                                        "device", "outside", "code", "choice", "start", "end"
                                    ],
                                    "description": "Gives the node its sign.",
                                },
                                "group": text("The id of its group."),
                                "path": text("Its file in the project: a click opens it."),
                                "when": text("Timeline only: the date or time."),
                                "lines": {
                                    "type": "array",
                                    "items": { "type": "string" },
                                    "description": "Classes only: fields and methods.",
                                },
                                "accent": yes("The one node that matters most."),
                            },
                            "required": ["id", "name"],
                        },
                    },
                    "edges": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "from": text("Id of a node."),
                                "to": text("Id of a node."),
                                "label": text("One or two words, or nothing."),
                                "style": { "type": "string", "enum": ["solid", "dashed"] },
                                "reply": yes("Sequence only: this message is an answer."),
                                "both": yes("The arrow points both ways."),
                                "accent": yes("The one path that matters most."),
                            },
                            "required": ["from", "to"],
                        },
                    },
                    "groups": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "id": text("Used by nodes."),
                                "name": text("One to three words."),
                                "parent": text("The group around this one."),
                            },
                            "required": ["id", "name"],
                        },
                    },
                    "direction": {
                        "type": "string",
                        "enum": ["down", "right"],
                        "description": "Leave it out: Usta takes what fits.",
                    },
                })),
                "required": ["id", "title", "kind", "nodes"],
            }),
        },
        Entry {
            name: CHART,
            about: "Draw a chart in the chat from real numbers: line or area over time, bar for \
                    comparing (long names lie down by themselves), stacked, scatter, parts of a \
                    whole. Give the numbers in the call, or name a CSV file of the project. At \
                    most four series; give the one that matters as accent, the rest goes grey. \
                    Two measures with different units are two charts. Never invent or smooth \
                    numbers.",
            input: json!({
                "type": "object",
                "properties": heading(json!({
                    "kind": {
                        "type": "string",
                        "enum": ["line", "area", "bar", "stacked", "scatter", "parts"],
                    },
                    "labels": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "What stands along x, one for each value: names, or \
                                        dates as 2026-12-22.",
                    },
                    "series": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "name": text("Leave it out for a single series."),
                                "values": {
                                    "type": "array",
                                    "items": { "type": ["number", "null"] },
                                },
                                "points": {
                                    "type": "array",
                                    "items": { "type": "array", "items": { "type": "number" } },
                                    "description": "Scatter only: [x, y] pairs.",
                                },
                            },
                        },
                    },
                    "y": {
                        "type": "object",
                        "properties": {
                            "name": text("What is measured."),
                            "unit": text("For example ms, %, $."),
                        },
                    },
                    "x": {
                        "type": "object",
                        "properties": {
                            "name": text("Only when the labels do not say it."),
                            "unit": text("For example min."),
                        },
                    },
                    "file": {
                        "type": "object",
                        "description": "A CSV file with a header line, instead of labels and \
                                        series.",
                        "properties": {
                            "path": text("Inside the project."),
                            "x": text("The column along x."),
                            "series": { "type": "array", "items": { "type": "string" } },
                        },
                        "required": ["path"],
                    },
                    "limits": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "name": text("For example Goal."),
                                "value": { "type": "number" },
                            },
                            "required": ["name", "value"],
                        },
                        "description": "Lines to compare with: a goal, a limit, an average.",
                    },
                    "accent": text("The name of the one series or label that matters most."),
                    "horizontal": yes("Lay the bars down. Usta decides it by the names."),
                })),
                "required": ["id", "title", "kind"],
            }),
        },
        Entry {
            name: PICTURE,
            about: "Draw an illustration in the chat as SVG, for what a diagram or a chart cannot \
                    show: a mechanism, a cross-section, a floor plan, a screen sketch. The page \
                    is black (#050505): light lines #ededed and #9b9b9b, #2ddcc8 for the one \
                    thing that matters, flat fills such as #141414, lines of 1 to 2 px, no \
                    shadows, no frame around the whole. A viewBox about 600 wide, text of 12 to \
                    14 px that stays clear of the lines. Shapes, paths, text, gradients and clip \
                    paths are drawn; scripts, images, links, filters and animations are left out.",
            input: json!({
                "type": "object",
                "properties": heading(json!({
                    "svg": text("One <svg> element with a viewBox."),
                })),
                "required": ["id", "title", "svg"],
            }),
        },
    ]
}
