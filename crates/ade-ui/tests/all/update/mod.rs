mod leaves;
mod look;
mod stays;

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_release::{Elsewhere, Fault, Offer, Staged};
use ade_ui::release::{self, Brought, Hands, Heard, Way};
use ade_ui::shortcuts::LookForUpdate;
use ade_ui::{Shell, ids, layout_memory};
use gpui_kit::base::test_support::texts;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext};

use crate::support::keys::bind;
use crate::support::settings::click;
use crate::support::yard::desk;
use crate::support::{cockpit, feed, frame, open, project};

const DIGEST: &str = "sha256:825030a129e7a9dd119bfe159d6128631464470fbd1fe85cc5263579fc4f006a";

const UNTIL_THE_BAR_LOOKS: u64 = 21;

type Result = std::result::Result<Brought, Fault>;

struct Stand {
    answer: Arc<Mutex<Heard>>,
    brings: Arc<Mutex<Result>>,
    offers: Arc<Mutex<Vec<String>>>,
    begun: Arc<AtomicUsize>,
}

fn answer(tag: &str) -> Heard {
    let asset = serde_json::json!({ "name": "Usta.dmg", "size": 31_293_975, "digest": DIGEST });
    let body = "## What's Changed\n* A log one can read by @dev in https://example.com/22\n";
    let answer = serde_json::json!({ "tag_name": tag, "assets": [asset], "body": body });
    Heard::Answer(answer.to_string())
}

fn staged(tag: &str) -> Staged {
    let Heard::Answer(answer) = answer(tag) else {
        unreachable!()
    };
    Staged {
        bundle: PathBuf::from("/work/.Usta.app.update"),
        place: PathBuf::from("/work/Usta.app"),
        release: Offer::from_answer(&answer).unwrap().release,
        code_hash: "00".to_owned(),
    }
}

impl Stand {
    fn with(way: Way, cx: &mut VisualTestContext) -> Self {
        let ready = Ok(Brought::Staged(staged("v0.3.0-beta.41")));
        let stand = Self {
            answer: Arc::new(Mutex::new(answer("v0.3.0-beta.41"))),
            brings: Arc::new(Mutex::new(ready)),
            offers: Arc::default(),
            begun: Arc::default(),
        };
        let (heard, brings) = (Arc::clone(&stand.answer), Arc::clone(&stand.brings));
        let (offers, begun) = (Arc::clone(&stand.offers), Arc::clone(&stand.begun));
        let hands = Hands {
            finds: Arc::new(move || way),
            brings: Arc::new(move |offer, _, _| {
                offers.lock().unwrap().push(offer.tag.clone());
                brings.lock().unwrap().clone()
            }),
            begins: Arc::new(move |_| {
                begun.fetch_add(1, Ordering::SeqCst);
                Ok(())
            }),
        };
        let door: release::Door = Arc::new(move || heard.lock().unwrap().clone());
        cx.update(|_, cx| release::watch("0.2.0", Some("31"), door, hands, cx));
        cx.run_until_parked();
        passes(2, cx);
        stand
    }

    fn brings(&self, brings: Result) {
        *self.brings.lock().unwrap() = brings;
    }

    fn answers(&self, heard: Heard) {
        *self.answer.lock().unwrap() = heard;
    }

    fn begun(&self) -> usize {
        self.begun.load(Ordering::SeqCst)
    }
}

fn at_home(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let projects = ["harbor", "kiln"].map(|name| BusEvent::Project(Arc::new(project(name))));
    feed(&shell, cx, projects.into());
    (shell, cx)
}

fn shows(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some_and(|found| found.visible()))
}

fn label(id: &'static str, cx: &mut VisualTestContext) -> String {
    frame(cx);
    cx.update(|window, _| {
        let found = window.try_find(id);
        let label = found.and_then(|found| found.label().map(ToString::to_string));
        label.unwrap_or_default()
    })
}

fn cell_says(cx: &mut VisualTestContext) -> String {
    let texts = cx.update(|window, _| {
        let texts = texts(window).into_iter();
        let own = texts.filter(|text| text.path().contains(&ids::BAR_VERSION.into()));
        own.map(|text| text.text().to_string()).collect::<Vec<_>>()
    });
    texts.join(" ")
}

fn says(cx: &mut VisualTestContext) -> (String, String) {
    passes(1, cx);
    (label(ids::BAR_VERSION, cx), cell_says(cx))
}

fn said(line: &str, cell: &str) -> (String, String) {
    (line.to_owned(), cell.to_owned())
}

fn offers(cx: &mut VisualTestContext) -> bool {
    label(ids::BAR_VERSION, cx).starts_with("Usta 0.3")
}

fn passes(seconds: u64, cx: &mut VisualTestContext) {
    for _ in 0..seconds {
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
    frame(cx);
}

fn asks(cx: &mut VisualTestContext) -> bool {
    frame(cx);
    cx.update(|window, cx| window.has_active_dialog(cx))
}

#[gpui_kit::test]
fn an_update_goes_from_its_offer_to_the_restart(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::with(Way::Itself, cx);
    let offer = said("Usta 0.3, New version", "Update to 0.3");
    assert_eq!(says(cx), offer);
    assert!(
        stand.offers.lock().unwrap().is_empty(),
        "nothing without a click"
    );

    click(ids::BAR_VERSION, cx);
    assert!(!asks(cx), "the cell says what it does and does it");
    assert_eq!(says(cx), said("Usta 0.3, Ready", "Restart"));
    assert_eq!(*stand.offers.lock().unwrap(), ["v0.3.0-beta.41"]);
    assert_eq!(stand.begun(), 0, "nothing restarts without a click");

    click(ids::BAR_VERSION, cx);
    assert!(!asks(cx), "nobody works");
    assert_eq!(stand.begun(), 1);
}

#[gpui_kit::test]
fn a_new_version_says_what_it_is_good_for(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let _stand = Stand::with(Way::Itself, cx);
    let headlines = ["ru Два чата рядом", "en Two chats side by side"].map(str::to_owned);
    cx.update(|_, cx| {
        layout_memory::change(cx, |kept| kept.release_headlines = headlines.into());
    });
    passes(UNTIL_THE_BAR_LOOKS, cx);
    let good_for = "Usta 0.3, Two chats side by side";
    assert_eq!(says(cx), said(good_for, "Update to 0.3"));
    click(ids::BAR_VERSION, cx);
    assert_eq!(says(cx), said("Usta 0.3, Ready", "Restart"));
}

#[gpui_kit::test]
fn what_went_wrong_is_named_and_has_a_button(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::with(Way::Itself, cx);
    let folder = PathBuf::from("/work");
    let needs = 240_000_000;
    stand.brings(Err(Fault::Damaged));
    click(ids::BAR_VERSION, cx);
    for (fault, line, act) in [
        (Fault::Damaged, "File is damaged", "Retry"),
        (Fault::Stopped { at: 41 }, "Stopped at 41%", "Retry"),
        (
            Fault::NoRoom {
                needs,
                folder: folder.clone(),
            },
            "Needs 240 MB",
            "Retry",
        ),
        (Fault::AnotherVersion, "Did not work", "Retry"),
        (Fault::Tool { tool: "ditto" }, "Did not work", "Retry"),
        (Fault::Elsewhere(Elsewhere::Image), "Did not work", "Retry"),
        (Fault::NoRights { folder }, "Can’t write here", "Show"),
    ] {
        stand.brings(Err(fault.clone()));
        click(ids::BAR_VERSION, cx);
        click(ids::QUESTION_ANSWER, cx);
        let spoken = format!("Usta 0.3, {line}");
        assert_eq!(says(cx), said(&spoken, line), "{fault:?}");
        click(ids::BAR_VERSION, cx);
        assert_eq!(label(ids::QUESTION_ANSWER, cx), act, "{fault:?}");
        click(ids::QUESTION_CANCEL, cx);
    }
    assert_eq!(stand.begun(), 0);

    click(ids::BAR_VERSION, cx);
    assert_eq!(
        label(ids::QUESTION_OTHER, cx),
        "Retry",
        "once the folder is open"
    );
    stand.brings(Ok(Brought::Staged(staged("v0.3.0-beta.41"))));
    click(ids::QUESTION_OTHER, cx);
    assert_eq!(says(cx), said("Usta 0.3, Ready", "Restart"));
}

#[gpui_kit::test]
fn a_wrong_signature_does_not_offer_to_try_at_once(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::with(Way::Itself, cx);
    stand.brings(Err(Fault::WrongSignature));
    click(ids::BAR_VERSION, cx);
    let wrong = said("Usta 0.3, Wrong signature", "Wrong signature");
    assert_eq!(says(cx), wrong);
    click(ids::BAR_VERSION, cx);
    assert!(asks(cx), "the reason is told in the window");
    assert_eq!(stand.offers.lock().unwrap().len(), 1);
}

#[gpui_kit::test]
fn no_connection_stops_at_nothing(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::with(Way::Itself, cx);
    stand.answers(Heard::Nobody);
    click(ids::BAR_VERSION, cx);
    assert_eq!(says(cx), said("Usta 0.3, Stopped at 0%", "Stopped at 0%"));
    assert!(stand.offers.lock().unwrap().is_empty());
}

#[gpui_kit::test]
fn a_release_that_was_taken_back_is_no_longer_offered(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::with(Way::Itself, cx);
    stand.answers(answer("v0.1.0-beta.20"));
    click(ids::BAR_VERSION, cx);
    assert!(!offers(cx));
    assert!(
        stand.offers.lock().unwrap().is_empty(),
        "never an older one"
    );
}

#[gpui_kit::test]
fn a_copy_without_a_signature_says_what_its_button_does(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let stand = Stand::with(Way::Unsigned, cx);
    assert_eq!(says(cx), said("Usta 0.3, Install by hand", "Download 0.3"));
    stand.brings(Ok(Brought::Image(PathBuf::from("/work/Usta.dmg"))));
    click(ids::BAR_VERSION, cx);
    assert_eq!(says(cx), said("Usta 0.3, Downloaded", "Downloaded"));
    assert_eq!(stand.begun(), 0);
}

#[gpui_kit::test]
fn later_hides_it_until_the_next_version_and_settings_keep_it(cx: &mut TestAppContext) {
    let (shell, cx) = at_home(cx);
    bind(&shell, cx);
    let stand = Stand::with(Way::Itself, cx);
    let look = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.dispatch_action(Box::new(LookForUpdate), cx));
        cx.run_until_parked();
    };
    look(cx);
    assert!(asks(cx), "the command tells what is new");
    click(ids::QUESTION_OTHER, cx);
    assert!(!offers(cx));
    click(ids::BAR_SETTINGS, cx);
    assert_eq!(label(ids::SETTINGS_RELEASE, cx), "Update");

    stand.answers(answer("v0.3.1-beta.42"));
    cx.update(|_, cx| {
        layout_memory::change(cx, |kept| {
            kept.release_asked_at = kept.release_asked_at.map(|at| at - 90_000);
        });
    });
    cx.executor().advance_clock(Duration::from_secs(60 * 60));
    cx.run_until_parked();
    assert_eq!(says(cx), said("Usta 0.3.1, New version", "Update to 0.3.1"));
}

#[gpui_kit::test]
fn the_command_finds_an_update_and_says_when_there_is_none(cx: &mut TestAppContext) {
    let (shell, cx) = at_home(cx);
    bind(&shell, cx);
    let look = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.dispatch_action(Box::new(LookForUpdate), cx));
        cx.run_until_parked();
        asks(cx)
    };
    assert!(!look(cx), "a copy that does not look");
    let stand = Stand::with(Way::Itself, cx);
    stand.answers(answer("v0.2.0-beta.31"));
    assert!(look(cx), "it is known already");
    click(ids::QUESTION_ANSWER, cx);
    assert!(!offers(cx));
    assert!(!look(cx), "this is the newest");
    stand.answers(answer("v0.3.0-beta.41"));
    assert!(look(cx));
}

fn works(shell: &Entity<Shell>, id: SessionId, status: AgentStatus, cx: &mut VisualTestContext) {
    let mut said = cockpit(shell, cx).read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    said.agent_status = status;
    said.touch();
    said.updated_at += chrono::Duration::milliseconds(5);
    feed(shell, cx, vec![BusEvent::Session(Arc::new(said))]);
}

fn asks_before_it_stops(status: AgentStatus, cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    assert!(desk.start("usta/one", cx));
    let (session, _) = desk.started(None, cx);
    works(&shell, session, status, cx);
    let stand = Stand::with(Way::Itself, cx);
    click(ids::BAR_VERSION, cx);

    click(ids::BAR_VERSION, cx);
    assert!(asks(cx), "{status:?}");
    assert_eq!(label(ids::QUESTION_ANSWER, cx), "When they finish");
    assert_eq!(label(ids::QUESTION_OTHER, cx), "Restart now");
    click(ids::QUESTION_CANCEL, cx);
    assert_eq!(says(cx), said("Usta 0.3, Ready", "Restart"));
    passes(10, cx);
    assert_eq!(stand.begun(), 0, "a no is a no");

    click(ids::BAR_VERSION, cx);
    click(ids::QUESTION_ANSWER, cx);
    assert_eq!(says(cx), said("Usta 0.3, After 1 agent", "After 1 agent"));
    passes(30, cx);
    assert_eq!(stand.begun(), 0, "{status:?} still");

    click(ids::BAR_VERSION, cx);
    assert!(asks(cx), "Now asks as well, a click may be a slip");
    click(ids::QUESTION_CANCEL, cx);
    assert_eq!(says(cx), said("Usta 0.3, After 1 agent", "After 1 agent"));

    click(ids::BAR_VERSION, cx);
    click(ids::QUESTION_OTHER, cx);
    assert_eq!(stand.begun(), 1);
}

#[gpui_kit::test]
fn a_restart_asks_before_it_stops_an_agent_that_works(cx: &mut TestAppContext) {
    asks_before_it_stops(AgentStatus::Working, cx);
}

#[gpui_kit::test]
fn a_restart_asks_before_it_stops_an_agent_that_waits_for_an_answer(cx: &mut TestAppContext) {
    asks_before_it_stops(AgentStatus::NeedsYou, cx);
}

#[gpui_kit::test]
fn the_restart_comes_by_itself_when_everybody_has_finished(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    assert!(desk.start("usta/one", cx));
    let (session, _) = desk.started(None, cx);
    works(&shell, session, AgentStatus::Working, cx);
    let stand = Stand::with(Way::Itself, cx);
    click(ids::BAR_VERSION, cx);
    click(ids::BAR_VERSION, cx);
    click(ids::QUESTION_ANSWER, cx);
    passes(5, cx);
    assert_eq!(stand.begun(), 0);
    desk.finish(session, cx);
    passes(5, cx);
    assert_eq!(stand.begun(), 1);
}
