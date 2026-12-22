#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_draw::mermaid::read;
use ade_draw::{Body, Diagram, Heads, Kind, Look, Sequence, Step, Style};

fn diagram(source: &str) -> Diagram {
    match read(source).unwrap().body {
        Body::Diagram(diagram) => diagram,
        other => panic!("{other:?}"),
    }
}

fn sequence(source: &str) -> Sequence {
    match read(source).unwrap().body {
        Body::Sequence(sequence) => sequence,
        other => panic!("{other:?}"),
    }
}

fn edges(diagram: &Diagram) -> Vec<String> {
    let name = |at: usize| diagram.nodes[at].name.as_str();
    diagram
        .edges
        .iter()
        .map(|edge| {
            let line = if edge.dashed { ".." } else { "--" };
            let (start, end) = match edge.heads {
                Heads::End => ("", ">"),
                Heads::Start => ("<", ""),
                Heads::Both => ("<", ">"),
                Heads::Neither => ("", ""),
            };
            let label = if edge.label.is_empty() {
                String::new()
            } else {
                format!(" {}", edge.label)
            };
            format!(
                "{} {start}{line}{end} {}{label}",
                name(edge.from),
                name(edge.to)
            )
        })
        .collect()
}

#[test]
fn a_flowchart_is_read_with_its_shapes_links_and_groups() {
    let read = diagram(
        "---\ntitle: Orders\n---\nflowchart LR\n  %% a note\n  A[\"Web<br/>React\"] -->|\"POST /order\"| B(API)\n  \
         B --> C{Paid?}; C -- yes --> D[(Orders DB)]\n  C -. no .-> E & F\n  subgraph core [Core]\n    \
         direction TB\n    D\n    subgraph inner\n      G([Queue])\n    end\n  end\n  D ==> G\n  A <--> F\n  E --- F\n  \
         classDef hot fill:#f00\n  class A hot\n  E:::hot --> core",
    );
    assert_eq!(
        edges(&read),
        [
            "Web --> API POST /order",
            "API --> Paid?",
            "Paid? --> Orders DB yes",
            "Paid? ..> E no",
            "Paid? ..> F no",
            "Orders DB --> Queue",
            "Web <--> F",
            "E -- F",
            "E --> Orders DB",
        ]
    );
    assert_eq!(read.nodes[0].note, "React");
    assert_eq!(read.nodes[2].look, Look::Choice);
    assert_eq!(read.nodes[3].kind, Some(Kind::Database));
    assert_eq!(read.nodes[3].group, Some(0));
    assert_eq!(read.groups[0].name, "Core");
    assert_eq!(read.groups[1].parent, Some(0));
    assert!(read.edges[5].matters);
}

#[test]
fn links_in_one_line_and_long_links_are_read() {
    let read =
        diagram("graph TD\nA-->B-->C\nB---->D\nA-.->D\nid-1 --> node_2\nA ~~~ C\nA --text--- D");
    assert_eq!(
        edges(&read),
        [
            "A --> B",
            "B --> C",
            "B --> D",
            "A ..> D",
            "id-1 --> node_2",
            "A -- D text"
        ]
    );
}

#[test]
fn a_sequence_is_read_with_replies_notes_and_blocks() {
    let read = sequence(
        "sequenceDiagram\n  autonumber\n  actor U as Человек\n  participant S as Server\n  U->>+S: Login\n  \
         alt ok\n    S-->>-U: Token\n  else wrong\n    S--xU: 401\n  end\n  Note over U,S: Done\n  S->>S: log\n  \
         loop every minute\n  U-)S: ping\n  end",
    );
    assert_eq!(read.actors.len(), 2);
    assert_eq!(read.actors[0].name, "Человек");
    assert_eq!(read.actors[0].kind, Some(Kind::Person));
    let steps: Vec<String> = read
        .steps
        .iter()
        .map(|step| match step {
            Step::Message {
                from,
                to,
                text,
                reply,
                ..
            } => format!("{from}>{to} {text} {reply}"),
            Step::Note { from, to, text } => format!("note {from}-{to} {text}"),
            Step::Open { word, text } => format!("{word} {text}"),
            Step::Else { text } => format!("else {text}"),
            Step::Close => "end".to_owned(),
        })
        .collect();
    assert_eq!(
        steps,
        [
            "0>1 Login false",
            "alt ok",
            "1>0 Token true",
            "else wrong",
            "1>0 401 true",
            "end",
            "note 0-1 Done",
            "1>1 log false",
            "loop every minute",
            "0>1 ping false",
            "end",
        ]
    );
}

#[test]
fn states_are_read_with_their_start_their_end_and_what_is_inside() {
    let read = diagram(
        "stateDiagram-v2\n  [*] --> Idle\n  Idle --> Working : prompt\n  state Working {\n    [*] --> Thinking\n    \
         Thinking --> Tool\n  }\n  state \"Waits for you\" as W\n  Working --> W\n  W --> Idle: answer\n  Idle --> [*]\n  \
         note right of W : amber\n  state c <<choice>>\n  W --> c",
    );
    assert_eq!(read.style, Style::States);
    assert_eq!(read.nodes[0].look, Look::Start);
    assert_eq!(read.groups[0].name, "Working");
    let waits = read
        .nodes
        .iter()
        .find(|node| node.name == "Waits for you")
        .unwrap();
    assert_eq!(waits.note, "amber");
    let told = edges(&read);
    assert!(told.contains(&"Idle -->  prompt".to_owned()), "{told:?}");
    assert!(
        told.contains(&"Tool --> Waits for you".to_owned()),
        "{told:?}"
    );
    assert!(told.contains(&"Waits for you --> Idle answer".to_owned()));
    assert!(read.nodes.iter().any(|node| node.look == Look::End));
}

#[test]
fn classes_and_tables_are_read_with_their_lines() {
    let read = diagram(
        "classDiagram\n  Animal <|-- Duck\n  Animal : +int age\n  class Duck{\n    +String beak\n    +swim()\n  }\n  \
         Order \"1\" *-- \"many\" Item : holds\n  <<interface>> Animal\n  Repo ..|> Store~T~",
    );
    assert_eq!(
        edges(&read),
        [
            "Animal <-- Duck extends",
            "Order --> Item holds, 1 : many",
            "Repo ..> Store<T> implements"
        ]
    );
    assert_eq!(read.nodes[0].lines, ["+int age"]);
    assert_eq!(read.nodes[0].note, "interface");
    assert_eq!(read.nodes[1].lines, ["+String beak", "+swim()"]);
    let tables = diagram(
        "erDiagram\n  CUSTOMER ||--o{ ORDER : places\n  ORDER {\n    int id PK\n    string note\n  }",
    );
    assert_eq!(edges(&tables), ["CUSTOMER -- ORDER places, 1 : 0..n"]);
    assert_eq!(tables.nodes[1].lines, ["int id PK", "string note"]);
}

#[test]
fn small_kinds_are_read_too() {
    let pie = read("pie title Time\n  \"Reading\" : 40\n  \"Tests\" : 60.5").unwrap();
    assert_eq!(pie.title, "Time");
    assert!(
        matches!(pie.body, Body::Chart(chart) if chart.series[0].values == [Some(40.0), Some(60.5)])
    );
    let line =
        read("timeline\n  title Usta\n  2026-12-18 : First commit\n  2026-12-20 : Bridge : Hooks")
            .unwrap();
    assert!(matches!(line.body, Body::Timeline(line) if line.moments[1].note == "Hooks"));
    let mind = diagram("mindmap\n  root((Usta))\n    Chat\n      Feed\n    Panel");
    assert_eq!(
        edges(&mind),
        ["Usta --> Chat", "Chat --> Feed", "Usta --> Panel"]
    );
}

#[test]
fn what_is_not_known_is_said_with_its_line() {
    let why = |source: &str| read(source).unwrap_err().to_string();
    assert_eq!(
        why("gantt\n  title A"),
        "line 1: a “gantt” diagram is not drawn yet"
    );
    assert_eq!(
        why("graph TD\nA --> B\nA ??? B"),
        "line 3: “A ??? B” is not read yet"
    );
    assert_eq!(why(""), "there is nothing to draw");
    assert_eq!(why("graph TD"), "there is nothing to draw");
    assert_eq!(
        why("stateDiagram-v2\nstate A {\nB --> C"),
        "the diagram is not finished"
    );
    assert!(read(&"graph TD\n".repeat(4_000)).is_err());
}

#[test]
fn no_text_makes_the_reader_stumble() {
    let pieces = [
        "graph TD",
        "A",
        "-->",
        "[",
        "]",
        "|",
        "\"",
        "{",
        "}",
        "((",
        "é",
        "日本",
        "-",
        ".",
        "subgraph",
        "end",
        ";",
        "&",
        ":::",
        "@{",
        "x",
        "\n",
        " ",
        "sequenceDiagram",
        "->>",
        ":",
        "stateDiagram",
        "[*]",
        "classDiagram",
        "<|--",
        "~",
        "erDiagram",
        "||--o{",
        "mindmap",
        "pie",
        "timeline",
        "<<",
        ">>",
        "note right of",
        "%%",
        "---",
        "<br/>",
        "#",
        "=",
    ];
    let mut dice: u64 = 88_172_645_463_325_252;
    for _ in 0..4_000 {
        let mut text = String::new();
        for _ in 0..18 {
            dice ^= dice << 13;
            dice ^= dice >> 7;
            dice ^= dice << 17;
            text.push_str(pieces[usize::try_from(dice % pieces.len() as u64).unwrap()]);
            if dice.is_multiple_of(3) {
                text.push(' ');
            }
        }
        let _ = read(&text);
    }
}
