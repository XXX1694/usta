use ade_core::{BusEvent, BusRecv, EventBus, EventId, SessionId, TraceKind, TracePayload};
use ade_draw::{Body, Drawing};
use ade_mcp::{Toolbox, catalog, drawing};
use serde_json::{Value, json};
use tempfile::TempDir;

struct Easel {
    toolbox: Toolbox,
    session: SessionId,
    bus: ade_core::BusSubscription,
    project: TempDir,
    _home: TempDir,
}

fn easel() -> Easel {
    let (home, project) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let bus = EventBus::default();
    let subscription = bus.subscribe();
    let toolbox = Toolbox::new(bus, home.path());
    let session = SessionId::new();
    toolbox.works_in(session, project.path());
    Easel {
        toolbox,
        session,
        bus: subscription,
        project,
        _home: home,
    }
}

impl Easel {
    async fn call(&self, tool: &str, arguments: Value) -> (bool, String) {
        let reply = self.toolbox.call(self.session, tool, arguments).await;
        (reply.failed, reply.text)
    }

    fn told(&mut self) -> Vec<(EventId, TraceKind, TracePayload)> {
        let mut told = Vec::new();
        while let Some(heard) = self.bus.try_recv() {
            if let BusRecv::Event(BusEvent::Trace(event)) = heard {
                told.push((event.id, event.kind, event.payload.clone()));
            }
        }
        told
    }
}

fn plan(title: &str) -> Value {
    json!({
        "id": "plan", "title": title, "kind": "flow",
        "nodes": [{ "id": "a", "name": "API" }, { "id": "b", "name": "Database" }],
        "edges": [{ "from": "a", "to": "b" }],
    })
}

#[tokio::test]
async fn a_drawing_goes_to_the_chat_and_the_same_id_changes_it() {
    let mut easel = easel();
    let (failed, said) = easel.call("draw_diagram", plan("First")).await;
    assert!(!failed && said.contains("2 nodes, 1 edge"), "{said}");
    let first = easel.told();
    assert_eq!(first.len(), 1);
    let (id, kind, payload) = &first[0];
    assert_eq!(*kind, TraceKind::Drawing);
    let TracePayload::Drawing { key, drawing } = payload else {
        panic!("{payload:?}");
    };
    assert_eq!(key, "plan");
    let kept: Drawing = serde_json::from_value(drawing.clone()).unwrap();
    assert!(matches!(kept.body, Body::Diagram(diagram) if diagram.edges.len() == 1));

    let (_, said) = easel.call("draw_diagram", plan("Second")).await;
    assert!(said.starts_with("Changed"), "{said}");
    let second = easel.told();
    assert_eq!(second[0].0, *id);
    assert!(matches!(second[1].2, TracePayload::Redrawn { drawing } if drawing == *id));
}

#[tokio::test]
async fn what_cannot_be_drawn_is_said_to_the_agent_and_not_to_the_chat() {
    let mut easel = easel();
    let (failed, said) = easel
        .call("draw_diagram", json!({ "title": "Empty" }))
        .await;
    assert!(failed && said.contains("nodes"), "{said}");
    let svg = json!({ "id": "p", "title": "P", "svg": "<svg viewBox='0 0 9 9'><path d='M0 0'/><script/></svg>" });
    let (failed, said) = easel.call("draw_picture", svg).await;
    assert!(!failed && said.contains("Left out: script."), "{said}");
    assert_eq!(easel.told().len(), 1);
}

#[tokio::test]
async fn a_picture_the_renderer_refuses_is_said_to_the_agent_and_not_to_the_chat() {
    let mut easel = easel();
    easel
        .toolbox
        .judges_pictures(|svg| match svg.contains("<use") {
            true => Err("SVG data parsing failed cause nodes limit reached.".to_owned()),
            false => Ok(()),
        });
    let picture = |inside: &str| {
        let svg = format!("<svg viewBox='0 0 9 9'><path id='a' d='M0 0h9'/>{inside}</svg>");
        json!({ "id": "p", "title": "P", "svg": svg })
    };
    let (failed, said) = easel
        .call("draw_picture", picture("<use href='#a'/>"))
        .await;
    assert!(failed, "{said}");
    assert!(
        said.starts_with("Not drawn, the user sees nothing"),
        "{said}"
    );
    assert!(
        said.contains("It says: SVG data parsing failed cause nodes limit reached. Correct"),
        "{said}"
    );
    assert!(easel.told().is_empty());
    let (failed, said) = easel.call("draw_picture", picture("")).await;
    assert!(
        !failed && said.starts_with("Drawn: the user sees it now."),
        "{said}"
    );
    let (failed, said) = easel.call("draw_diagram", plan("Plan")).await;
    assert!(!failed && said.starts_with("Drawn:"), "{said}");
    assert_eq!(easel.told().len(), 2);
}

#[tokio::test]
async fn a_chart_reads_a_file_of_the_project_and_nothing_outside_it() {
    let easel = easel();
    std::fs::write(
        easel.project.path().join("t.csv"),
        "day,build\n1,20\n2,18\n",
    )
    .unwrap();
    let ask =
        |path: &str| json!({ "id": "c", "title": "C", "kind": "line", "file": { "path": path } });
    let (failed, said) = easel.call("draw_chart", ask("t.csv")).await;
    assert!(!failed && said.contains("1 series, 2 points"), "{said}");
    let outside = TempDir::new().unwrap();
    let secret = outside.path().join("s.csv");
    std::fs::write(&secret, "a,b\n1,2\n").unwrap();
    std::os::unix::fs::symlink(&secret, easel.project.path().join("link.csv")).unwrap();
    for path in [
        "/etc/hosts",
        "../s.csv",
        "link.csv",
        "none.csv",
        ".",
        secret.to_str().unwrap(),
    ] {
        let (failed, said) = easel.call("draw_chart", ask(path)).await;
        assert!(failed, "{path}: {said}");
        assert!(!said.contains("1,2"), "{said}");
    }
}

#[test]
fn the_agent_is_told_when_to_draw_within_what_claude_code_reads() {
    let told = format!("{} {}", drawing::INSTRUCTIONS, catalog::INSTRUCTIONS);
    assert!(told.chars().count() <= 2_048, "{}", told.chars().count());
    for word in ["infographic", "инфографика"] {
        assert!(drawing::INSTRUCTIONS.contains(word), "{word}");
        let entries = drawing::entries().into_iter();
        let named = entries.filter(|entry| entry.about.contains(word));
        let named: Vec<&str> = named.map(|entry| entry.name).collect();
        assert_eq!(named, ["draw_chart", "draw_picture"], "{word}");
    }
    for word in ["рисунок", "сурет", "draw_picture", "Preview"] {
        assert!(drawing::INSTRUCTIONS.contains(word), "{word}");
    }
    let asked = [
        ("draw_diagram", ["схема", "сызба", "сұлба"]),
        ("draw_chart", ["график", "диаграмма", "инфографика"]),
        (
            "draw_picture",
            ["картинка", "сурет", "инфографика жасап бер"],
        ),
    ];
    for (tool, words) in asked {
        let mut entries = drawing::entries().into_iter();
        let about = entries.find(|entry| entry.name == tool).unwrap().about;
        for word in words {
            assert!(about.contains(word), "{tool}: {word}");
        }
    }
    let sent = catalog::as_sent();
    assert_eq!(sent.len(), catalog::entries().len());
    assert!(
        sent.iter()
            .all(|tool| tool.starts_with(r#"{"#) && tool.contains("mcp__usta__"))
    );
    for entry in drawing::entries() {
        assert!(entry.about.chars().count() <= 2_048);
        assert!(entry.input["properties"]["id"].is_object());
        assert!(!entry.about.contains("  "), "{}", entry.about);
    }
    assert_eq!(
        drawing::allowed("usta"),
        "mcp__usta__draw_diagram,mcp__usta__draw_chart,mcp__usta__draw_picture,\
         mcp__usta__suggest_rule"
    );
}
