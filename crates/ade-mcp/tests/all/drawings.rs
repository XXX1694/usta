use ade_core::{BusEvent, BusRecv, EventBus, EventId, SessionId, TraceKind, TracePayload};
use ade_draw::picture::{Refusal, Sight};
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
        .judges_pictures(|picture| match picture.svg.contains("<use") {
            true => Err(Refusal {
                why: "SVG data parsing failed cause nodes limit reached.".to_owned(),
                passes: picture.svg.contains("<circle"),
            }),
            false => Ok(WHOLE),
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
    let (failed, said) = easel
        .call("draw_picture", picture("<use href='#a'/><circle r='1'/>"))
        .await;
    assert!(
        failed && said.ends_with("reached. Call the tool again in a minute."),
        "{said}"
    );
    assert!(
        !said.contains("Correct the SVG") && easel.told().is_empty(),
        "{said}"
    );
    let (failed, said) = easel.call("draw_picture", picture("")).await;
    assert!(
        !failed && said.starts_with("Drawn: the user sees it now."),
        "{said}"
    );
    let (failed, said) = easel.call("draw_diagram", plan("Plan")).await;
    assert!(!failed && said.starts_with("Drawn:"), "{said}");
    assert_eq!(easel.told().len(), 2);
}

const PLATE: usize = 800_000;
const WHOLE: Sight = Sight {
    all: PLATE,
    painted: 40_000,
    seen: 40_000,
};

fn seen_on_black(picture: &ade_draw::Picture) -> Result<Sight, Refusal> {
    let svg = &picture.svg;
    let root = &svg[..svg.find('>').unwrap()];
    let is_lit = root.contains(" fill=\"#ededed\"");
    let (painted, seen) = match () {
        () if svg.contains("id=\"nothing\"") => (30, 30),
        () if svg.contains("id=\"ground\"") && is_lit => (PLATE, PLATE),
        () if svg.contains("id=\"ground\"") => (PLATE, PLATE - 30_000),
        () if svg.contains("id=\"own\"") => (40_000, 90),
        () if svg.contains("id=\"cards\"") => (500_000, 40_000),
        () if is_lit => (40_000, 40_000),
        () => (40_000, 0),
    };
    Ok(Sight {
        all: PLATE,
        painted,
        seen,
    })
}

fn kept_svg(told: &[(EventId, TraceKind, TracePayload)]) -> String {
    let TracePayload::Drawing { drawing, .. } = &told[0].2 else {
        panic!("{told:?}");
    };
    let kept: Drawing = serde_json::from_value(drawing.clone()).unwrap();
    match kept.body {
        Body::Picture(picture) => picture.svg,
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn a_picture_as_dark_as_the_page_is_lit_or_said_to_the_agent() {
    let mut easel = easel();
    easel.toolbox.judges_pictures(seen_on_black);
    let picture = |root: &str, inside: &str| {
        let svg = format!("<svg viewBox='0 0 9 9' {root}>{inside}</svg>");
        json!({ "id": "p", "title": "P", "svg": svg })
    };
    let shape = "<path d='M0 0h9'/>";
    for root in ["fill='#000'", "fill='black'", "fill='rgb(0,0,0)'"] {
        let (failed, said) = easel.call("draw_picture", picture(root, shape)).await;
        assert!(
            !failed && said.contains("drawn in the ink of the page"),
            "{root}: {said}"
        );
        let kept = kept_svg(&easel.told());
        assert!(
            kept.contains(" fill=\"#ededed\"") && !kept.contains("#000"),
            "{kept}"
        );
    }
    let (failed, said) = easel
        .call(
            "draw_picture",
            picture("fill='currentColor' color='#111'", shape),
        )
        .await;
    assert!(!failed && said.contains("ink of the page"), "{said}");
    assert!(kept_svg(&easel.told()).contains(" fill=\"#ededed\" color=\"#ededed\""));

    let own = "<path id='own' fill='#000' d='M0 0h9'/>";
    let (failed, said) = easel
        .call("draw_picture", picture("fill='#000'", own))
        .await;
    assert!(failed, "{said}");
    assert!(
        said.contains("nearly all of this picture is the colour of the page"),
        "{said}"
    );
    assert!(easel.told().is_empty());

    let nothing = "<path id='nothing' d='M99 99h9'/>";
    let (failed, said) = easel.call("draw_picture", picture("", nothing)).await;
    assert!(
        failed && said.contains("nothing of this picture is painted"),
        "{said}"
    );
    assert!(easel.told().is_empty());

    let cards = "<rect id='cards' width='9' height='9' fill='#141414'/><path stroke='#111' \
                 d='M0 0'/><path stroke='black' d='M0 0'/><text fill='#ededed'>a</text>";
    let (failed, said) = easel.call("draw_picture", picture("", cards)).await;
    assert!(!failed && said.contains("Most of it is dark"), "{said}");
    easel.told();

    let ground = "<rect id='ground' width='9' height='9' fill='#fff'/><text>a</text>";
    let (failed, said) = easel
        .call("draw_picture", picture("fill='#111'", ground))
        .await;
    assert!(
        !failed && !said.contains("dark") && !said.contains("ink of the page"),
        "{said}"
    );
    assert!(kept_svg(&easel.told()).contains(" fill=\"#111\""));
}

#[tokio::test]
async fn without_a_renderer_a_dark_picture_is_still_noted() {
    let mut easel = easel();
    let svg = "<svg viewBox='0 0 9 9'><path stroke='#111' d='M0 0'/><path stroke='black' \
               d='M0 0'/><path fill='#1a1a1a' d='M0 0'/></svg>";
    let asked = json!({ "id": "p", "title": "P", "svg": svg });
    let (failed, said) = easel.call("draw_picture", asked).await;
    assert!(!failed && said.contains("Most of it is dark"), "{said}");
    assert_eq!(easel.told().len(), 1);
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
