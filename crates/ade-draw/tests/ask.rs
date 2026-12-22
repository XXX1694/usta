#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_draw::ask::{CHART, DIAGRAM, PICTURE, Wish, read};
use ade_draw::{Body, Chart, Diagram, Form, Guess, Kind, Step, Style};
use serde_json::{Value, json};

fn asked(tool: &str, arguments: Value) -> Result<Wish, String> {
    read(tool, &arguments, &|path| match path {
        "times.csv" => Ok("day,build,test\n2026-12-01,48,120\n2026-12-02,41,\n".to_owned()),
        _ => Err(format!("{path} is not a file of the project.")),
    })
}

fn diagram(arguments: Value) -> Diagram {
    match asked(DIAGRAM, arguments).unwrap().drawing.body {
        Body::Diagram(diagram) => diagram,
        other => panic!("{other:?}"),
    }
}

fn chart(arguments: Value) -> Chart {
    match asked(CHART, arguments).unwrap().drawing.body {
        Body::Chart(chart) => chart,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_diagram_is_read_from_what_is_connected_with_what() {
    let wish = asked(
        DIAGRAM,
        json!({
            "id": "How It Works", "title": "Usta", "caption": "Events flow\ndown.", "kind": "architecture",
            "groups": [{ "id": "core", "name": "Core" }, { "id": "db", "name": "Store", "parent": "core" }],
            "nodes": [
                { "id": "ui", "name": "ade-ui", "kind": "code", "path": "crates/ade-ui", "note": "GPUI" },
                { "id": "sql", "name": "SQLite", "kind": "database", "group": "db", "accent": true },
                { "id": "x", "name": "Bus", "group": "New group" }
            ],
            "edges": [{ "from": "ui", "to": "sql", "label": "reads", "style": "dashed" }, { "from": "Bus", "to": "ui" }],
        }),
    )
    .unwrap();
    assert_eq!(wish.key, "how-it-works");
    assert_eq!(wish.drawing.says, "Events flow down.");
    let Body::Diagram(read) = &wish.drawing.body else {
        panic!();
    };
    assert_eq!(read.style, Style::Architecture);
    assert_eq!(read.nodes[0].kind, Some(Kind::Code));
    assert_eq!(read.nodes[0].path.as_deref(), Some("crates/ade-ui"));
    assert_eq!(read.groups[1].parent, Some(0));
    assert_eq!(read.groups[2].name, "New group");
    assert!(read.edges[0].dashed && read.nodes[1].matters);
    assert_eq!((read.edges[1].from, read.edges[1].to), (2, 0));
    let spoken = wish.drawing.spoken();
    assert!(spoken.contains("ade-ui → SQLite: reads"), "{spoken}");
}

#[test]
fn a_sequence_and_a_timeline_come_through_the_same_door() {
    let wish = asked(
        DIAGRAM,
        json!({
            "id": "login", "title": "Login", "kind": "sequence",
            "nodes": [{ "id": "a", "name": "App" }, { "id": "b", "name": "API", "kind": "service" }],
            "edges": [{ "from": "a", "to": "b", "label": "POST" }, { "from": "b", "to": "a", "label": "200", "reply": true }],
        }),
    )
    .unwrap();
    let Body::Sequence(sequence) = wish.drawing.body else {
        panic!();
    };
    assert!(matches!(&sequence.steps[1], Step::Message { reply: true, text, .. } if text == "200"));
    let wish = asked(
        DIAGRAM,
        json!({ "title": "История", "kind": "timeline", "nodes": [{ "name": "Начало", "when": "2026-12-18", "note": "Окно" }] }),
    )
    .unwrap();
    assert_eq!(wish.key, "история");
    assert!(
        matches!(wish.drawing.body, Body::Timeline(line) if line.moments[0].when == "2026-12-18")
    );
}

#[test]
fn what_cannot_be_drawn_says_what_is_wrong() {
    let why = |tool: &str, arguments: Value| asked(tool, arguments).unwrap_err();
    let node = json!([{ "id": "a", "name": "A" }]);
    assert!(why(DIAGRAM, json!({ "title": "T" })).contains("nodes"));
    let lost = json!({ "title": "T", "nodes": node, "edges": [{ "from": "a", "to": "cache" }] });
    assert_eq!(
        why(DIAGRAM, lost),
        "Edge 1 names “cache”, and no node has this id."
    );
    assert!(
        why(
            DIAGRAM,
            json!({ "title": "T", "kind": "gantt", "nodes": node })
        )
        .contains("gantt")
    );
    assert!(why(DIAGRAM, json!({ "nodes": node })).contains("id"));
    let crowd: Vec<Value> = (0..61)
        .map(|ix| json!({ "id": ix.to_string(), "name": "N" }))
        .collect();
    assert!(why(DIAGRAM, json!({ "title": "T", "nodes": crowd })).contains("60"));
    assert!(why(CHART, json!({ "title": "T" })).contains("series"));
    assert!(why(CHART, json!({ "title": "T", "kind": "radar" })).contains("radar"));
    assert!(
        why(
            CHART,
            json!({ "title": "T", "file": { "path": "/etc/passwd" } })
        )
        .contains("project")
    );
    let few = json!({ "title": "T", "labels": ["a"], "series": [{ "values": [1, 2] }] });
    assert!(why(CHART, few).contains("1 labels for 2 values"));
    assert!(why(PICTURE, json!({ "title": "T" })).contains("svg"));
    assert!(why(DIAGRAM, json!("text")).contains("object"));
}

#[test]
fn a_chart_takes_numbers_from_the_call_or_from_a_file() {
    let read = chart(json!({
        "title": "Build", "kind": "bar", "y": { "name": "Time", "unit": "s" },
        "labels": ["a", "b"], "series": [{ "name": "Now", "values": [1.5, "2,000"] }],
        "limits": [{ "name": "Goal", "value": 3 }], "accent": "b",
    }));
    assert_eq!(read.form, Form::Bar);
    assert_eq!(read.series[0].values, [Some(1.5), Some(2000.0)]);
    assert_eq!(read.limits[0].value, 3.0);
    let read = chart(
        json!({ "title": "T", "file": { "path": "times.csv", "x": "day", "series": ["test"] } }),
    );
    assert_eq!(read.labels, ["2026-12-01", "2026-12-02"]);
    assert_eq!(read.series[0].values, [Some(120.0), None]);
    assert_eq!(read.y.name, "test");
    let read = chart(json!({ "title": "T", "file": "times.csv" }));
    assert_eq!(read.series.len(), 2);
    let read = chart(
        json!({ "title": "T", "kind": "scatter", "series": [{ "points": [[1, 2], [3, 4]] }] }),
    );
    assert_eq!(read.series[0].at, [1.0, 3.0]);
}

#[test]
fn a_drawing_comes_back_from_the_store_as_it_was() {
    let calls = [
        (
            DIAGRAM,
            json!({ "title": "A", "nodes": ["one", "two"], "edges": [{ "from": "one", "to": "two" }] }),
        ),
        (
            CHART,
            json!({ "title": "B", "series": [{ "values": [1, null, 3] }] }),
        ),
        (
            PICTURE,
            json!({ "title": "C", "svg": "<svg viewBox='0 0 9 9'><path d='M0 0L9 9'/></svg>" }),
        ),
    ];
    for (tool, arguments) in calls {
        let drawing = asked(tool, arguments).unwrap().drawing;
        let stored = serde_json::to_string(&drawing).unwrap();
        let back: ade_draw::Drawing = serde_json::from_str(&stored).unwrap();
        assert_eq!(back, drawing);
        assert!(back.figure(600.0, &Guess).width > 0.0);
    }
}

#[test]
fn an_empty_or_a_strange_diagram_does_not_break_the_layout() {
    for arguments in [
        json!({ "title": "one", "nodes": ["a"] }),
        json!({ "title": "self", "nodes": ["a"], "edges": [{ "from": "a", "to": "a", "label": "again" }] }),
        json!({ "title": "loose", "nodes": ["a", "b", "c", "d"] }),
        json!({ "title": "both", "nodes": ["a", "b"], "edges": [{ "from": "a", "to": "b" }, { "from": "b", "to": "a" }] }),
        json!({ "title": "groups", "nodes": [{ "id": "a", "group": "g" }], "groups": ["g", "empty"] }),
    ] {
        let read = diagram(arguments);
        let figure = ade_draw::Drawing {
            title: String::new(),
            says: String::new(),
            body: Body::Diagram(read),
        }
        .figure(600.0, &Guess);
        assert!(figure.width > 0.0 && figure.height > 0.0 && figure.height < 600.0);
    }
}
