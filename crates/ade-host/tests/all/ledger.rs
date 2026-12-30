use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_bridge::Forwarder;
use ade_core::{
    AgentStatus, BusEvent, Cause, Effort, SessionChange, SessionId, Store, StoreAsk, StoreTrouble,
    TaskSession, TraceKind, Unsent, WindowId, wire,
};
use ade_host::Letters;
use ade_host::wire::{LedgerIs, NotWritten, ToHost, ToWindow};
use serde_json::json;

use crate::house::House;
use crate::window::{PATIENCE, Window};

fn store(folder: &Path) -> Store {
    Store::open(&folder.join("usta.db")).unwrap()
}

fn living(title: &str) -> TaskSession {
    let mut session = TaskSession::new(title, "Fix it", "/work/harbor");
    session.agent_status = AgentStatus::Working;
    session
}

async fn until<T>(what: &str, mut looks: impl FnMut() -> Option<T>) -> T {
    let begun = Instant::now();
    loop {
        if let Some(found) = looks() {
            return found;
        }
        assert!(begun.elapsed() < PATIENCE, "{what}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

async fn opens(window: &mut Window) {
    let mut ledger = window.welcome.ledger.clone();
    while ledger != LedgerIs::Open {
        if let ToWindow::Ledger(told) = window.hears().await {
            ledger = told;
        }
    }
}

async fn written(window: &mut Window, number: u64) -> Option<NotWritten> {
    loop {
        if let ToWindow::Written(of, error) = window.hears().await
            && of == number
        {
            return error;
        }
    }
}

async fn changed(window: &mut Window) -> TaskSession {
    loop {
        if let ToWindow::Event(event) = window.hears().await
            && let Ok(BusEvent::Session(session)) = wire::read(&event)
        {
            return TaskSession::clone(&session);
        }
    }
}

fn hooks(folder: &Path, session: SessionId, event: &str, body: serde_json::Value) -> String {
    let mut child = Command::new(Forwarder::at(folder).script)
        .args(["notify", event])
        .env("USTA_SESSION", session.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(body.to_string().as_bytes()).unwrap();
    drop(stdin);
    String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_window_says_what_changes_and_the_host_writes_it_into_its_own_copy() {
    let folder = tempfile::tempdir().unwrap();
    let old = TaskSession::new("From last week", "", "/work/harbor");
    store(folder.path()).upsert_session(&old).unwrap();
    let house = House::keeping(folder).await;
    let mut window = house.lets_in(WindowId::new()).await;
    opens(&mut window).await;
    let mut letters = Letters::default();
    let mut tells = |event: BusEvent| letters.writes(&event).unwrap();
    let change = |id, change| BusEvent::Change(id, Arc::new(change));

    let new = living("New");
    window
        .says(tells(BusEvent::Session(Arc::new(new.clone()))))
        .await;
    window
        .says(tells(change(new.id, SessionChange::Effort(Effort::Max))))
        .await;
    let told = changed(&mut window).await;
    assert_eq!((told.id, told.effort), (new.id, Some(Effort::Max)));

    let noted = SessionChange::Noted("Resuming".into());
    window.says(tells(change(old.id, noted))).await;
    let told = changed(&mut window).await;
    assert_eq!((told.id, told.title.as_str()), (old.id, "From last week"));

    let reads = store(house.folder.path());
    until("both to be written", || {
        let new = reads.session(new.id).unwrap()?;
        let old = reads.session(old.id).unwrap()?;
        let is_so = new.effort == Some(Effort::Max) && old.activity.as_deref() == Some("Resuming");
        is_so.then_some(())
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_window_wants_written_is_written_once_and_answered() {
    let folder = tempfile::tempdir().unwrap();
    let [kept, gone] = ["Kept", "Gone"].map(|title| TaskSession::new(title, "", "/work/harbor"));
    {
        let store = store(folder.path());
        store.upsert_session(&kept).unwrap();
        store.upsert_session(&gone).unwrap();
    }
    let house = House::keeping(folder).await;
    let mut window = house.lets_in(WindowId::new()).await;
    let mut marked = kept.clone();
    marked.rename("Given by hand");
    let words = Unsent {
        text: "half a thought".to_owned(),
        ..Unsent::default()
    };
    let asks = [
        StoreAsk::Marks {
            session: Box::new(marked),
        },
        StoreAsk::Delete { session: gone.id },
        StoreAsk::Unsent {
            session: kept.id,
            words: words.clone(),
        },
        StoreAsk::LendPort {
            copy: "/copies/harbor/1".into(),
            first: 42_000,
        },
        StoreAsk::Rehouse {
            project: ade_core::ProjectId::new(),
            old: "/work/harbor".into(),
            new: "/work/port".into(),
            stay: Vec::new(),
        },
    ];
    for (number, ask) in (1..).zip(asks) {
        window.says(ToHost::Write(number, ask.clone())).await;
        assert_eq!(written(&mut window, number).await, None, "{ask:?}");
    }
    let reads = store(house.folder.path());
    let found = reads.session(kept.id).unwrap().unwrap();
    assert_eq!(found.given_title.as_deref(), Some("Given by hand"));
    assert_eq!(reads.session(gone.id).unwrap(), None);
    assert_eq!(reads.unsent().unwrap().get(&kept.id), Some(&words));
    let lent = [(42_000, "/copies/harbor/1".into())];
    assert_eq!(reads.ports_lent().unwrap(), lent);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_is_heard_and_written_down_while_no_window_is_open() {
    let house = House::keeping(tempfile::tempdir().unwrap()).await;
    let session = living("Night");
    {
        let mut window = house.lets_in(WindowId::new()).await;
        opens(&mut window).await;
        let new = BusEvent::Session(Arc::new(session.clone()));
        window.says(Letters::default().writes(&new).unwrap()).await;
        while !matches!(window.hears().await, ToWindow::Heard(1)) {}
    }
    let folder = house.folder.path().to_owned();
    let id = session.id;
    let prompt = json!({
        "hook_event_name": "UserPromptSubmit",
        "session_id": "6020c294-1a2b-4c3d-8e9f-001122334455",
        "cwd": "/work/harbor",
        "prompt": "Count the ships",
    });
    let said = tokio::task::spawn_blocking(move || hooks(&folder, id, "UserPromptSubmit", prompt));
    assert_eq!(said.await.unwrap(), "");
    let reads = store(house.folder.path());
    let row = until("the prompt to be written", || {
        let rows = reads.trace_events(id).unwrap();
        rows.into_iter().find(|row| row.kind == TraceKind::Prompt)
    })
    .await;
    assert!(row.summary.contains("Count the ships"), "{}", row.summary);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_host_puts_everyone_to_rest_whom_the_last_one_took_along() {
    let folder = tempfile::tempdir().unwrap();
    {
        let store = store(folder.path());
        for number in 0..60 {
            store.upsert_session(&living(&number.to_string())).unwrap();
        }
    }
    let house = House::keeping(folder).await;
    let mut window = house.lets_in(WindowId::new()).await;
    opens(&mut window).await;
    let sessions = store(house.folder.path()).sessions().unwrap();
    assert_eq!(sessions.len(), 60);
    for session in sessions {
        assert_eq!(session.agent_status, AgentStatus::Failed);
        assert_eq!(session.trouble.unwrap().cause, Cause::Cut);
    }
    let last = living("The last");
    let new = BusEvent::Session(Arc::new(last.clone()));
    window.says(Letters::default().writes(&new).unwrap()).await;
    while !matches!(window.hears().await, ToWindow::Heard(1)) {}
    let folder = house.stops().await;
    let found = store(folder.path()).session(last.id).unwrap().unwrap();
    assert!(!found.is_active(), "it ended with its host");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_history_that_cannot_be_opened_costs_no_terminal() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("usta.db"), "not a database, not at all").unwrap();
    let house = House::keeping(folder).await;
    let mut window = house.lets_in(WindowId::new()).await;
    let shut = loop {
        if let LedgerIs::Shut(shut) = &window.welcome.ledger {
            break shut.clone();
        }
        if let ToWindow::Ledger(LedgerIs::Shut(shut)) = window.hears().await {
            break shut;
        }
    };
    assert_eq!(shut.trouble, StoreTrouble::Damaged);
    let ask = StoreAsk::Delete {
        session: SessionId::new(),
    };
    window.says(ToHost::Write(1, ask)).await;
    assert_eq!(written(&mut window, 1).await, Some(shut));
    window.runs("echo still here; read x").await;
}

async fn hears(
    folder: &Path,
    session: SessionId,
    event: &'static str,
    mut body: serde_json::Value,
) {
    body["hook_event_name"] = event.into();
    body["session_id"] = "6020c294-1a2b-4c3d-8e9f-001122334455".into();
    body["cwd"] = "/work/harbor".into();
    let folder = folder.to_owned();
    let said = tokio::task::spawn_blocking(move || hooks(&folder, session, event, body));
    assert_eq!(said.await.unwrap(), "");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_woken_under_a_new_host_works_on_under_its_launch() {
    let house = House::keeping(tempfile::tempdir().unwrap()).await;
    let session = living("Port it");
    let id = session.id;
    let mut window = house.lets_in(WindowId::new()).await;
    opens(&mut window).await;
    let new = BusEvent::Session(Arc::new(session));
    window.says(Letters::default().writes(&new).unwrap()).await;
    while !matches!(window.hears().await, ToWindow::Heard(1)) {}
    let folder = house.folder.path().to_owned();
    let task = json!({
        "tool_name": "Agent", "tool_use_id": "toolu_a",
        "tool_input": { "description": "Port one", "run_in_background": true },
    });
    let mut launched = task.clone();
    launched["tool_response"] =
        json!({ "isAsync": true, "status": "async_launched", "agentId": "a1" });
    let own = |mut body: serde_json::Value| {
        body["agent_id"] = "a1".into();
        body["agent_type"] = "general-purpose".into();
        body
    };
    hears(
        &folder,
        id,
        "UserPromptSubmit",
        json!({ "prompt": "Port it" }),
    )
    .await;
    hears(&folder, id, "PreToolUse", task).await;
    hears(&folder, id, "PostToolUse", launched).await;
    hears(&folder, id, "SubagentStart", own(json!({}))).await;
    let ported = json!({ "last_assistant_message": "Ported.", "background_tasks": [] });
    hears(&folder, id, "SubagentStop", own(ported)).await;
    let reads = store(&folder);
    until("the report to be written", || {
        let rows = reads.trace_events(id).unwrap();
        rows.into_iter().find(|row| row.parent_id.is_some())
    })
    .await;
    drop((reads, window));

    let house = House::keeping(house.stops().await).await;
    let mut window = house.lets_in(WindowId::new()).await;
    opens(&mut window).await;
    let resumed = BusEvent::Change(id, Arc::new(SessionChange::Noted("Resuming".into())));
    window
        .says(Letters::default().writes(&resumed).unwrap())
        .await;
    changed(&mut window).await;
    let folder = house.folder.path().to_owned();
    let letter = json!({
        "tool_name": "SendMessage", "tool_use_id": "toolu_m",
        "tool_input": { "to": "a1", "message": "And build it" },
    });
    let mut woke = letter.clone();
    woke["tool_response"] = json!({ "success": true, "resumedAgentId": "a1" });
    let builds = json!({
        "tool_name": "Bash", "tool_use_id": "toolu_x",
        "tool_input": { "command": "make build" },
    });
    hears(
        &folder,
        id,
        "UserPromptSubmit",
        json!({ "prompt": "Now build it" }),
    )
    .await;
    hears(&folder, id, "PreToolUse", letter).await;
    hears(&folder, id, "PostToolUse", woke).await;
    hears(&folder, id, "SubagentStart", own(json!({}))).await;
    hears(&folder, id, "PreToolUse", own(builds)).await;

    let reads = store(&folder);
    let (step, rows) = until("the step of the woken agent to be written", || {
        let rows = reads.trace_events(id).unwrap();
        let step = rows.iter().find(|row| row.summary.contains("make build"));
        step.cloned().map(|step| (step, rows))
    })
    .await;
    let mut launches = rows.iter().filter(|row| row.kind == TraceKind::Subagent);
    let launch = launches.find(|row| row.parent_id.is_none()).unwrap();
    assert_eq!(step.parent_id, Some(launch.id));
}
