use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ade_core::{AgentStatus, BusEvent, Project, TaskSession, title_of};
use ade_ui::Shell;
use ade_ui::closed::as_in_a_release;
use ade_ui::prefs;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::{cockpit, feed, frame, open, project, wait_until};

const TASK: &str = "please look at the cart, it loses items when a guest signs in";

struct Pretend {
    port: u16,
    calls: Arc<AtomicUsize>,
}

fn answer(mut stream: TcpStream, said: &str) {
    let mut asked = Vec::new();
    let mut piece = [0; 4096];
    while let Ok(size) = stream.read(&mut piece) {
        asked.extend_from_slice(&piece[..size]);
        let text = String::from_utf8_lossy(&asked);
        let is_whole = text.starts_with("GET") || text.trim_end().ends_with('}');
        if size == 0 || (is_whole && text.contains("\r\n\r\n")) {
            break;
        }
    }
    let body = serde_json::json!({ "message": { "content": said } }).to_string();
    let head = format!("HTTP/1.1 200 OK\r\ncontent-length: {}\r\n\r\n", body.len());
    drop(stream.write_all(format!("{head}{body}").as_bytes()));
}

fn pretend(said: &'static str) -> Pretend {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let calls = Arc::new(AtomicUsize::new(0));
    let heard = Arc::clone(&calls);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            heard.fetch_add(1, Ordering::SeqCst);
            answer(stream, said);
        }
    });
    Pretend { port, calls }
}

fn chosen(on: bool, port: u16, cx: &mut VisualTestContext) {
    cx.update(|_, cx| {
        prefs::change(cx, |prefs| {
            prefs.local_model.on = on;
            prefs.local_model.port = port;
            prefs.local_model.name = "small".to_owned();
        });
    });
}

fn begins(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> (Project, TaskSession) {
    let project = project("harbor");
    let title = title_of(TASK).unwrap();
    let session = TaskSession::new(title, TASK, project.root.clone())
        .with_project(project.id)
        .with_agent_status(AgentStatus::Working);
    let events = vec![
        BusEvent::Project(project.clone().into()),
        BusEvent::Session(session.clone().into()),
    ];
    feed(shell, cx, events);
    (project, session)
}

fn title(shell: &Entity<Shell>, of: &TaskSession, cx: &mut VisualTestContext) -> String {
    cockpit(shell, cx).read_with(cx, |cockpit, _| {
        cockpit.state().session(of.id).unwrap().title.clone()
    })
}

#[gpui_kit::test]
fn a_model_that_nobody_asked_for_is_never_called(cx: &mut TestAppContext) {
    let model = pretend("Keep the cart at sign-in");
    let (shell, cx) = open(cx, None);
    assert!(
        !cx.update(|_, cx| prefs::read(cx).local_model.on),
        "off at first"
    );
    chosen(false, model.port, cx);
    let (_, session) = begins(&shell, cx);
    frame(cx);
    assert_eq!(title(&shell, &session, cx), session.title);
    assert_eq!(model.calls.load(Ordering::SeqCst), 0);
}

#[gpui_kit::test]
fn a_release_with_the_door_shut_calls_no_model(cx: &mut TestAppContext) {
    let model = pretend("Keep the cart at sign-in");
    let (shell, cx) = open(cx, None);
    chosen(true, model.port, cx);
    as_in_a_release(|| {
        let (_, session) = begins(&shell, cx);
        frame(cx);
        assert_eq!(title(&shell, &session, cx), session.title);
    });
    assert_eq!(model.calls.load(Ordering::SeqCst), 0);
}

#[gpui_kit::test]
fn a_better_title_comes_and_gives_way_to_claude_and_to_the_person(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let model = pretend("Keep the cart at sign-in");
    let (shell, cx) = open(cx, None);
    chosen(true, model.port, cx);
    let (_, session) = begins(&shell, cx);
    wait_until(cx, "the title of the local model", |cx| {
        title(&shell, &session, cx) == "Keep the cart at sign-in"
    });
    let again = BusEvent::Session(session.clone().into());
    feed(&shell, cx, vec![again]);
    assert_eq!(title(&shell, &session, cx), "Keep the cart at sign-in");

    let mut named = session.clone();
    named.title = "Cart merge at sign-in".to_owned();
    feed(&shell, cx, vec![BusEvent::Session(named.into())]);
    assert_eq!(title(&shell, &session, cx), "Cart merge at sign-in");
}

#[gpui_kit::test]
fn without_ollama_the_first_line_stays_the_title(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let (shell, cx) = open(cx, None);
    let gone = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = gone.local_addr().unwrap().port();
    drop(gone);
    chosen(true, port, cx);
    let (_, session) = begins(&shell, cx);
    frame(cx);
    assert_eq!(title(&shell, &session, cx), session.title);
}
