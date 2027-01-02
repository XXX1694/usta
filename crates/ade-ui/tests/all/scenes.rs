use std::time::Duration;

use ade_core::{AgentStatus, EventBus, GoBack, Scene, SessionId, TimelineItem, time};
use ade_ui::cockpit::{BackStands, CenterView, Cockpit, PanelTab, Review};
use ade_ui::{Shell, ids, stage};
use ade_words::{Tongue, here};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::pointer::bounds;
use crate::support::wakeups::let_cards_rest;
use crate::support::{cockpit, frame, open_on, wait_until};

struct Set<'a> {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    cx: &'a mut VisualTestContext,
}

fn set(scene: Scene, cx: &mut TestAppContext) -> Set<'_> {
    time::hold(Scene::held_at());
    let bus = EventBus::new(1_024);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    cx.update(|_, cx| {
        let toolbox = stage::scene_toolbox();
        stage::set(scene, &shell, toolbox, &bus, cx);
    });
    frame(cx);
    let cockpit = cockpit(&shell, cx);
    Set { shell, cockpit, cx }
}

impl Set<'_> {
    fn shown(&mut self) -> SessionId {
        self.cockpit
            .read_with(self.cx, |cockpit, _| cockpit.shown_session())
            .expect("the scene opens a session")
    }

    fn status(&mut self) -> AgentStatus {
        let id = self.shown();
        self.cockpit.read_with(self.cx, |cockpit, _| {
            cockpit.state().session(id).unwrap().agent_status
        })
    }

    fn rows(&mut self) -> usize {
        self.shell
            .read_with(self.cx, |shell, cx| shell.session().read(cx).row_count())
    }

    fn open_card(&mut self) -> Option<TimelineItem> {
        let id = self.shown();
        self.cockpit.read_with(self.cx, |cockpit, _| {
            cockpit.state().timeline(id)?.awaiting_user().cloned()
        })
    }

    fn sees(&mut self, id: impl Into<gpui_kit::ElementId>) -> bool {
        let id = id.into();
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    fn cue(&mut self) -> bool {
        let played = self.cx.update(|_, cx| {
            let stage = stage::current(cx).expect("a scene is set");
            stage.update(cx, |stage, cx| stage.cue(cx))
        });
        frame(self.cx);
        played
    }

    fn later(&mut self, millis: u64) {
        self.cx
            .executor()
            .advance_clock(Duration::from_millis(millis));
        frame(self.cx);
    }
}

#[gpui_kit::test]
fn the_chat_stands_still_until_it_is_told_to_move(cx: &mut TestAppContext) {
    let mut set = set(Scene::Chat, cx);
    let id = set.shown();
    assert!(set.sees(ids::SESSION_THINKING));
    assert!(set.sees(ids::COMPOSER_STOP), "the agent can be stopped");
    let can_send = set
        .cockpit
        .read_with(set.cx, |cockpit, cx| cockpit.can_send(cx));
    assert!(can_send, "a person can write to the agent of a scene");
    let worked = set.shell.read_with(set.cx, |shell, cx| {
        shell.session().read(cx).worked_for(id, cx)
    });
    assert!(worked.unwrap() >= Duration::from_secs(134));
    let git = set.cockpit.read_with(set.cx, |cockpit, _| {
        let session = cockpit.state().session(id).unwrap();
        let git = cockpit.git_of(session).expect("the scene has a repository");
        (git.stat(), session.diff)
    });
    assert_eq!(git.0, git.1);

    let rows = set.rows();
    set.later(30_000);
    assert_eq!(set.rows(), rows);
    assert!(set.cue());
    assert!(set.cue());
    assert_eq!(set.rows(), rows + 1);
}

#[gpui_kit::test]
fn a_task_given_at_once_stands_where_it_will_be_told(cx: &mut TestAppContext) {
    let mut set = set(Scene::ChatSent, cx);
    let id = set.shown();
    let queued = |set: &mut Set<'_>| {
        set.shell
            .read_with(set.cx, |shell, cx| shell.session().read(cx).queued(id))
    };
    assert_eq!(queued(&mut set).len(), 1, "Claude Code is still starting");
    assert!(set.sees(ids::SESSION_FIRST) && set.sees(ids::SESSION_STARTING));
    assert!(!set.sees(ids::SESSION_QUESTION));
    assert!(
        !set.sees(ids::QUEUE),
        "it is not said again above the field"
    );
    let words = |set: &mut Set<'_>, message| bounds(set.cx, ids::prompt(message)).unwrap();
    let given = set.shell.read_with(set.cx, |shell, cx| {
        shell.session().read(cx).given_first(id).unwrap()
    });
    set.later(300);
    let stood = words(&mut set, given);
    let caption = bounds(set.cx, ids::SESSION_FIRST_WAITS).unwrap();
    assert!(caption.top() >= stood.bottom() && caption.left() == stood.left());

    assert!(set.cue(), "Claude Code is there");
    frame(set.cx);
    assert!(queued(&mut set).is_empty());
    wait_until(set.cx, "the message to be told", |cx| {
        frame(cx);
        cx.update(|window, _| window.try_find(ids::SESSION_FIRST).is_none())
    });
    assert_eq!(set.rows(), 1);
    let told = set.cockpit.read_with(set.cx, |cockpit, _| {
        cockpit.state().timeline(id).unwrap().items()[0].key()
    });
    assert_eq!(words(&mut set, told), stood, "nothing has moved");
    assert!(!set.sees(ids::SESSION_FIRST_WAITS), "only this line goes");
}

#[gpui_kit::test]
fn the_proof_of_a_turn_stands_at_the_button_of_the_commit(cx: &mut TestAppContext) {
    let mut set = set(Scene::Chat, cx);
    let ready = set.cockpit.read_with(set.cx, |cockpit, _| {
        let mut known = cockpit.state().sessions().iter();
        let ready = known.find(|session| session.agent_status == AgentStatus::ReadyForReview);
        ready.unwrap().id
    });
    set.cockpit.update(set.cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Changes, cx);
        cockpit.open_session(ready, cx);
    });
    frame(set.cx);
    assert!(set.sees(ids::CHANGES_PROOF));
}

#[gpui_kit::test]
fn a_task_taken_back_leaves_the_question(cx: &mut TestAppContext) {
    let mut set = set(Scene::ChatSent, cx);
    let id = set.shown();
    set.cx
        .update(|window, cx| window.click(ids::queued_remove(id, 0), cx));
    frame(set.cx);
    assert!(!set.sees(ids::SESSION_FIRST));
    assert!(set.sees(ids::SESSION_QUESTION));
}

#[gpui_kit::test]
fn a_message_goes_into_the_chat_and_the_agent_carries_on(cx: &mut TestAppContext) {
    let mut set = set(Scene::ChatStart, cx);
    assert!(set.sees(ids::SESSION_BLANK));
    let id = set.shown();
    let review = set.cockpit.read_with(set.cx, |cockpit, _| {
        let session = cockpit.state().session(id).unwrap();
        cockpit.git_of(session).unwrap().review()
    });
    assert_eq!(review, Review::Clean, "nothing was done yet");
    set.cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("Add a dark theme to the trips list", cx);
        window.press("enter", cx);
    });
    frame(set.cx);
    assert_eq!(set.rows(), 1);
    assert_eq!(set.status(), AgentStatus::Working);
}

#[gpui_kit::test]
fn every_card_waits_and_an_answer_folds_it(cx: &mut TestAppContext) {
    let mut set = set(Scene::Permission, cx);
    let card = set.open_card().expect("a permission waits").key();
    assert!(set.sees(ids::permission_card(card)));
    let_cards_rest(set.cx);
    set.cx.update(|window, cx| {
        window.click(ids::permission_action(card, "allow"), cx);
    });
    frame(set.cx);
    assert!(set.open_card().is_none());
    assert_eq!(set.status(), AgentStatus::Working);
    for _ in 0..8 {
        set.later(2_500);
    }
    let id = set.shown();
    let done = set.cockpit.read_with(set.cx, |cockpit, _| {
        cockpit.state().session(id).unwrap().task_progress()
    });
    assert_eq!((done.done, done.total), (3, 3), "the subagent finished");
}

#[gpui_kit::test]
fn a_plan_an_edit_and_a_question_open_on_their_card(cx: &mut TestAppContext) {
    let mut set = set(Scene::Question, cx);
    let card = set.open_card().expect("a question waits").key();
    assert!(set.sees(ids::question_card(card)));
    for scene in [Scene::Plan, Scene::PermissionEdit] {
        let (told, bus) = (scene.set(), EventBus::new(256));
        let shell = set.shell.clone();
        set.cx.update(|_, cx| {
            stage::set(scene, &shell, stage::scene_toolbox(), &bus, cx);
        });
        frame(set.cx);
        assert_eq!(Some(set.shown()), told.shown);
        let card = set.open_card().expect("a card waits").key();
        assert!(set.sees(ids::permission_card(card)), "{}", scene.name());
    }
}

#[gpui_kit::test]
fn a_plan_has_the_window_for_itself_while_there_is_nothing_to_commit(cx: &mut TestAppContext) {
    let set = set(Scene::Plan, cx);
    let shown = |wide: f32, cx: &mut VisualTestContext| {
        cx.simulate_resize(size(px(wide), px(700.)));
        frame(cx);
        set.cockpit
            .read_with(cx, |cockpit, _| cockpit.panel_shown())
    };
    assert!(!shown(1440., set.cx));
    assert!(!shown(1000., set.cx));
    assert!(!shown(880., set.cx));
}

#[gpui_kit::test]
fn home_opens_on_home(cx: &mut TestAppContext) {
    let mut set = set(Scene::Home, cx);
    let (view, needing) = set.cockpit.read_with(set.cx, |cockpit, _| {
        (cockpit.view(), cockpit.state().needs_you_count())
    });
    assert_eq!((view, needing), (CenterView::Home, 2));
    assert!(set.sees(ids::HOME_PROJECTS));
}

#[gpui_kit::test]
fn the_phone_of_the_preview_is_live_and_takes_a_tap(cx: &mut TestAppContext) {
    let mut set = set(Scene::Preview, cx);
    let id = set.shown();
    let tab = set
        .cockpit
        .read_with(set.cx, |cockpit, _| cockpit.panel_tab());
    assert_eq!(tab, PanelTab::Preview);
    assert!(set.sees(ids::QA_CARD));
    let panel = set
        .shell
        .read_with(set.cx, |shell, _| shell.panel().clone());
    wait_until(set.cx, "the phone to show its screen", |cx| {
        panel.read_with(cx, |panel, cx| panel.has_frame(id, cx))
    });
    let cockpit = set.cockpit.clone();
    let picture = |cx: &mut VisualTestContext| {
        let viewport = cockpit.read_with(cx, |cockpit, _| cockpit.viewport(id));
        let pictures = viewport.unwrap().screens()[0].live().pictures();
        pictures.borrow().as_ref().map(|picture| picture.number)
    };
    let first = picture(set.cx);
    set.cx.update(|window, cx| {
        window.click(ids::preview_screen(0), cx);
    });
    wait_until(set.cx, "the tap to change the screen", |cx| {
        picture(cx) != first
    });
}

#[gpui_kit::test]
fn two_agents_at_one_phone_are_told_by_their_roles(cx: &mut TestAppContext) {
    let mut set = set(Scene::PreviewPair, cx);
    let id = set.shown();
    let panel = set
        .shell
        .read_with(set.cx, |shell, _| shell.panel().clone());
    wait_until(set.cx, "the phone to show its screen", |cx| {
        panel.read_with(cx, |panel, cx| panel.has_frame(id, cx))
    });
    frame(set.cx);
    let screen = set.cockpit.read_with(set.cx, |cockpit, _| {
        let viewport = cockpit.viewport(id).unwrap();
        viewport.screens()[0].id().to_owned()
    });
    let key = format!("{id}-{screen}");
    let roles = ["role-0", "role-1"].map(|name| {
        set.cx.update(|window, _| {
            let role = window.find(ids::live_button(&key, name));
            role.label().map(str::to_owned).unwrap()
        })
    });
    assert_eq!(roles, ["Tester", "Designer"]);
    for tongue in Tongue::ALL {
        let _here = here(tongue);
        set.cx.simulate_resize(size(px(880.), px(678.)));
        frame(set.cx);
        frame(set.cx);
        let (who, hold) = set.cx.update(|window, _| {
            let hold = window.find(ids::live_button(&key, "hold")).bounds();
            (window.find(ids::live_holder(&key)).bounds(), hold)
        });
        let are_apart = who.bottom() <= hold.top() || who.right() <= hold.left();
        assert!(are_apart, "{tongue:?}: {who:?} lies on {hold:?}");
    }
    let largest = ade_core::TextSize::nearest(130);
    set.cx
        .update(|_, cx| ade_ui::text_size::follow(largest, cx));
    set.cx.simulate_resize(size(px(880.), px(640.)));
    (0..4).for_each(|_| frame(set.cx));
    let is_told = set.sees(ids::live_button(&key, "so-many"));
    set.cx
        .update(|_, cx| ade_ui::text_size::follow(ade_core::TextSize::default(), cx));
    assert!(is_told, "two never look like one");
}

#[gpui_kit::test]
fn the_messages_of_a_scene_can_be_gone_back_to(cx: &mut TestAppContext) {
    let mut set = set(Scene::Return, cx);
    let id = set.shown();
    let messages = set
        .cockpit
        .read_with(set.cx, |cockpit, _| cockpit.messages_to_go_back_to(id));
    assert_eq!(messages.len(), 4, "{messages:?}");
    let wanted = GoBack {
        session_id: id,
        checkpoint: messages[3].0.id.clone(),
        seen: None,
        leave: vec!["docs/notes.md".to_owned()],
    };
    let cockpit = set.cockpit.clone();
    cockpit.update(set.cx, |cockpit, cx| cockpit.goes_back(wanted, cx));
    wait_until(set.cx, "the files to go back", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            let stands = cockpit.how_the_return_stands(id);
            matches!(stands, Some(BackStands::Went { .. }))
        })
    });
    frame(set.cx);
    assert!(set.sees(ids::SESSION_WENT_BACK));
}

#[gpui_kit::test]
fn a_scene_where_nothing_was_done_counts_no_commits(cx: &mut TestAppContext) {
    let mut set = set(Scene::Drawings, cx);
    set.cockpit.update(set.cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Changes, cx);
    });
    frame(set.cx);
    let told = set.cx.update(|window, _| {
        let drawn = texts(window);
        let told: Vec<String> = drawn.iter().map(|text| text.text().to_owned()).collect();
        told
    });
    assert!(
        told.iter().any(|it| it == "Not on the server yet"),
        "{told:?}"
    );
    assert!(!told.iter().any(|it| it.starts_with("0 commit")));
    assert!(!set.sees(ids::CHANGES_OPEN_PR), "nobody is sent to push");
}

#[gpui_kit::test]
fn the_scene_of_a_conflict_stands_on_a_real_one(cx: &mut TestAppContext) {
    for (scene, other) in [
        (Scene::Parted, "origin/main"),
        (Scene::PartedHere, "feature/flags"),
    ] {
        let mut set = set(scene, cx);
        let (cockpit, id) = (set.cockpit.clone(), set.shown());
        wait_until(set.cx, "the conflict", |cx| {
            cockpit.read_with(cx, |cockpit, _| {
                let session = cockpit.state().session(id).unwrap();
                let merging = cockpit.git_of(session).and_then(|git| git.merging.clone());
                merging.is_some_and(|it| it.other == other && it.left.len() == 1)
            })
        });
    }
}
