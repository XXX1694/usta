use std::time::Duration;

use ade_core::{AgentStatus, Changing, EventId, Unsent, time};
use ade_ui::ids;
use gpui_kit::TestAppContext;

use crate::support::agent::{write, written};
use crate::support::failing::{Stage, shows};
use crate::support::kept::{kept, open};
use crate::support::mac::until;
use crate::support::{self, cockpit, frame, open_session, quitting_warns, session};

const HANDS_REST: Duration = Duration::from_secs(1);

#[gpui_kit::test]
fn a_draft_and_the_queue_come_back_with_their_session(cx: &mut TestAppContext) {
    let kept = kept(0);
    let stage = Stage::new("start; hear; prompt; rest\n");
    let id =
        {
            let (desk, cx) = stage.opens(cx);
            desk.cockpit
                .update(cx, |cockpit, cx| cockpit.use_store(kept.store.clone(), cx));
            frame(cx);
            let id = desk.begins(stage.folder.path(), cx);
            kept.store.upsert_session(&desk.session(id, cx)).unwrap();
            desk.is_ready(id, cx);
            desk.says("fix the total", cx);
            until(cx, "the agent to work", |cx| {
                desk.session(id, cx).agent_status == AgentStatus::Working
            });
            desk.says("then add tests", cx);
            assert!(shows(ids::queued(id, 0), cx));
            write(cx, "и ещё одна мысль", "");
            cx.executor().advance_clock(HANDS_REST);
            until(cx, "the words to be stored", |_| {
                kept.store.unsent().unwrap().get(&id).is_some_and(|words| {
                    words.queued == ["then add tests"] && !words.text.is_empty()
                })
            });
            let warned = cx
                .update(|_, cx| quitting_warns(&desk.cockpit, cx))
                .unwrap();
            assert!(!warned.contains("queued"), "nothing is lost: {warned}");
            id
        };

    let mut ended = kept.store.session(id).unwrap().unwrap();
    ended.agent_status = AgentStatus::Done;
    let (shell, cx) = open(cx, &kept, &[&ended]);
    open_session(&shell, cx, id);
    assert_eq!(written(&shell, cx), "и ещё одна мысль");
    let waiting = cockpit(&shell, cx).read_with(cx, |cockpit, _| cockpit.queued_for(id));
    assert_eq!(waiting, 1);
}

#[gpui_kit::test]
fn a_draft_that_was_sent_or_wiped_does_not_come_back(cx: &mut TestAppContext) {
    let kept = kept(1);
    let other = session(&kept.project, "Another", AgentStatus::Done);
    let (shell, cx) = open(cx, &kept, &[&other, &kept.ended[0]]);
    open_session(&shell, cx, kept.ended[0].id);
    write(cx, "half a thought", "");
    open_session(&shell, cx, other.id);
    cx.executor().advance_clock(HANDS_REST);
    until(cx, "the draft to be stored", |_| {
        kept.store.unsent().unwrap().len() == 1
    });
    open_session(&shell, cx, kept.ended[0].id);
    assert_eq!(written(&shell, cx), "half a thought");
    support::keys::press(cx, "cmd-a");
    support::keys::press(cx, "backspace");
    cx.executor().advance_clock(HANDS_REST);
    until(cx, "the draft to be forgotten", |_| {
        kept.store.unsent().unwrap().is_empty()
    });
}

#[gpui_kit::test]
fn a_changed_message_comes_back_with_the_draft_under_it(cx: &mut TestAppContext) {
    let kept = kept(0);
    let coupons = session(&kept.project, "Coupons", AgentStatus::Idle);
    let changing = Changing {
        message: EventId::new(),
        said_at: time::now(),
        before: "half a thought".to_owned(),
        was_a_goal: false,
    };
    let words = Unsent {
        text: "Add the sheet of payment".to_owned(),
        changing: Some(changing),
        ..Unsent::default()
    };
    kept.store.upsert_session(&coupons).unwrap();
    kept.store.keep_unsent(coupons.id, &words).unwrap();
    let (shell, cx) = open(cx, &kept, &[&coupons]);
    open_session(&shell, cx, coupons.id);
    until(cx, "the words to come back", |cx| {
        written(&shell, cx) == "Add the sheet of payment"
    });
    assert!(shows(ids::COMPOSER_CHANGING, cx));
    write(cx, "", "escape");
    assert_eq!(written(&shell, cx), "half a thought");
}
