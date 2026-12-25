use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ade_core::{
    AfterRule, BusEvent, Cause, Morning, Notice, Outcome, PermissionDecision, QueueDo, QueueDraft,
    QueueReason, QueueStep, QueueTaskId, Store, TaskAfter, TaskCheck, TraceEvent, TraceKind,
    TracePayload, UserReply,
};
use ade_host::wire::ToHost;

use crate::window::PATIENCE;
use crate::yard::{Yard, a_folder_with_a_shop};

const TASKS: usize = 8;

struct Night {
    plain: QueueTaskId,
    proven: QueueTaskId,
    red: QueueTaskId,
    skipped: QueueTaskId,
    fell: QueueTaskId,
    asked: QueueTaskId,
    left: QueueTaskId,
    kept: QueueTaskId,
}

fn checked(line: &str, draft: QueueDraft) -> QueueDraft {
    QueueDraft {
        check: TaskCheck::Own(line.to_owned()),
        ..draft
    }
}

async fn puts_all_ahead(yard: &mut Yard) -> Night {
    let plain = yard.adds(yard.draft("plain work")).await;
    let total = checked("grep -q total result.txt", yard.draft("write the total"));
    let proven = yard.adds(total).await;
    let wrong = checked("grep -q sum result.txt", yard.draft("write no such thing"));
    let red = yard.adds(wrong).await;
    let after = QueueDraft {
        after: TaskAfter::Task(red, AfterRule::Good),
        ..yard.draft("build on it")
    };
    let skipped = yard.adds(after).await;
    let fell = yard.adds(yard.draft("this will crash")).await;
    let asked = yard.adds(yard.draft("one asks")).await;
    let line = "touch checking; grep -q continue result.txt || sleep 600";
    let left = checked(line, yard.draft("this one leaves"));
    let left = yard.adds(left).await;
    let last = QueueDraft {
        after: TaskAfter::Task(left, AfterRule::Any),
        ..yard.draft("this uses the plan")
    };
    let kept = yard.adds(last).await;
    Night {
        plain,
        proven,
        red,
        skipped,
        fell,
        asked,
        left,
        kept,
    }
}

async fn allows_what_is_asked(yard: &mut Yard) {
    let card = yard.shows_a_card().await;
    let TracePayload::Permission { request_id, .. } = card.payload else {
        unreachable!("a card of a permission was waited for");
    };
    let reply = UserReply::Permission {
        session_id: card.session_id,
        request_id,
        decision: PermissionDecision::AllowOnce,
        reason: None,
    };
    let written = ade_core::wire::write(&BusEvent::Reply(reply.into())).unwrap();
    yard.window.says(ToHost::Publish(1, written)).await;
}

async fn morning_of(store: &Store, is_whole: impl Fn(&[Morning]) -> bool) -> Vec<Morning> {
    let begun = Instant::now();
    loop {
        let mornings = store.mornings().unwrap();
        if is_whole(&mornings) {
            return Morning::in_order(mornings);
        }
        assert!(begun.elapsed() < PATIENCE, "{mornings:#?}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_night_of_eight_tasks_and_every_trouble_ends_with_a_true_morning() {
    let mut yard = Yard::opens().await;
    let night = puts_all_ahead(&mut yard).await;
    allows_what_is_asked(&mut yard).await;
    for id in [
        night.plain,
        night.proven,
        night.fell,
        night.asked,
        night.left,
    ] {
        yard.is_in(id, QueueStep::Done).await;
    }
    yard.is_in(night.red, QueueStep::Failed).await;
    let skipped = yard.is_in(night.skipped, QueueStep::Skipped).await;
    assert_eq!(skipped.reason, Some(QueueReason::BeforeNotGood));
    let kept = yard.is_in(night.kept, QueueStep::Limited).await;
    assert_eq!(kept.reason, Some(QueueReason::Reserve));
    yard.asks(QueueDo::SpendReserve).await;
    yard.is_in(night.kept, QueueStep::Done).await;

    let store = Store::open(&yard.at("usta.db")).unwrap();
    let is_proven = |id: QueueTaskId, all: &[Morning]| {
        let mut own = all.iter().filter(|it| it.task == id);
        own.any(|it| it.outcome == Outcome::Proven)
    };
    let all = morning_of(&store, |all| {
        let are_proven = [night.proven, night.left].map(|id| is_proven(id, all));
        all.len() == TASKS && are_proven == [true, true]
    })
    .await;
    let of = |id: QueueTaskId| all.iter().find(|it| it.task == id).unwrap();
    assert_eq!(all.first().unwrap().task, night.red, "what failed is first");
    assert_eq!(all.last().unwrap().task, night.skipped, "and this is last");
    for id in [night.plain, night.fell, night.asked, night.kept] {
        assert_eq!(of(id).outcome, Outcome::NotProven, "nothing checked it");
        assert!(of(id).notices.contains(&Notice::NoChecksChosen));
    }
    for (id, went_on) in [(night.fell, true), (night.left, true), (night.plain, false)] {
        let notices = &of(id).notices;
        assert_eq!(notices.contains(&Notice::WentOnAfterAFall), went_on);
    }
    assert_eq!(of(night.kept).cost.dollars, Some(0.75), "both parts of it");
    assert_eq!(store.runs_of(night.fell).unwrap().len(), 2);
    let ends = store.runs_of(night.fell).unwrap();
    assert_eq!(ends[0].exit, Some(Cause::Crashed { code: 3 }));

    let heard = fs::read_to_string(yard.at("heard")).unwrap();
    let mut heard: Vec<&str> = heard.lines().collect();
    heard.sort_unstable();
    let expected = [
        "continue",
        "continue",
        "continue",
        "one asks",
        "plain work",
        "this one leaves",
        "this uses the plan",
        "this will crash",
        "write no such thing",
        "write the total",
    ];
    assert_eq!(heard, expected, "each once, and three times to go on");
}

fn holds(folder: &Path, mark: &str, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let (path, kind) = (entry.path(), entry.file_type().unwrap());
        if kind.is_dir() {
            holds(&path, mark, found);
        } else if kind.is_file() {
            let bytes = fs::read(&path).unwrap_or_default();
            let is_there = bytes
                .windows(mark.len())
                .any(|part| part == mark.as_bytes());
            found.extend(is_there.then_some(path));
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_night_leaves_no_trace_of_the_env() {
    const MARK: &str = "USTA_LEAK_7f3a9c21";
    let (folder, shop) = a_folder_with_a_shop();
    let secret = shop.root.join(".env");
    fs::write(&secret, format!("API_KEY={MARK}\n")).unwrap();
    fs::write(shop.root.join(".gitignore"), ".env\n").unwrap();
    let mut yard = Yard::over(folder, shop).await;
    let id = yard.adds(yard.draft("one reads the settings")).await;
    let done = yard.is_in(id, QueueStep::Done).await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    morning_of(&store, |all| all.len() == 1).await;
    let rows = store.trace_events(done.session_id.unwrap()).unwrap();
    let is_the_command = |row: &TraceEvent| row.kind == TraceKind::Command;
    assert!(rows.iter().any(is_the_command), "the agent was heard");
    drop(store);
    drop(yard.window);
    let folder = yard.house.stops().await;
    let root = folder.path().canonicalize().unwrap();
    let mut found = Vec::new();
    holds(&root, MARK, &mut found);
    assert_eq!(found, [root.join("shop/.env")]);
}
