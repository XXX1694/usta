#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use ade_core::{
    AgentStatus, EventBus, EventId, PermissionDecision, Scene, SessionId, Standing, UserReply,
    WordKind, time,
};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::team::TeamView;
use ade_ui::{Shell, ids, prefs, stage};
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{
    ElementId, Entity, Subscription, TestAppContext, VisualTestContext, Window, point, px, size,
};

use support::wakeups::{live_for, pass, watch};
use support::{frame, keys, next_reply, open_on};

const SETTLED: usize = 90;
const BEATS: usize = 25;
const WIDE: (f32, f32) = (1440., 900.);
const NARROW: (f32, f32) = (880., 640.);

struct Set<'a> {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    team: Entity<TeamView>,
    bus: EventBus,
    cx: &'a mut VisualTestContext,
}

fn set(scene: Scene, (width, height): (f32, f32), cx: &mut TestAppContext) -> Set<'_> {
    time::hold(Scene::held_at());
    let bus = EventBus::new(1_024);
    let (shell, cx) = open_on(cx, &bus);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(width), px(height)));
    cx.update(|_, cx| {
        let toolbox = stage::scene_toolbox();
        stage::set(scene, &shell, toolbox, &bus, cx);
    });
    frame(cx);
    let cockpit = keys::bind(&shell, cx);
    let team = shell.read_with(cx, |shell, cx| shell.panel().read(cx).team().clone());
    let mut set = Set {
        shell,
        cockpit,
        team,
        bus,
        cx,
    };
    set.rest();
    set
}

impl Set<'_> {
    fn rest(&mut self) {
        pass(SETTLED, self.cx);
    }

    fn shown(&mut self) -> SessionId {
        let shown = |cockpit: &Cockpit, _: &_| cockpit.shown_session();
        self.cockpit.read_with(self.cx, shown).unwrap()
    }

    fn key(&mut self, at: usize) -> EventId {
        let id = self.shown();
        self.cockpit.read_with(self.cx, |cockpit, _| {
            let team = cockpit.state().team(id).unwrap();
            team.picture(time::now()).members[at].key().unwrap()
        })
    }

    fn standing(&mut self, at: usize) -> Standing {
        let id = self.shown();
        self.cockpit.read_with(self.cx, |cockpit, _| {
            let team = cockpit.state().team(id).unwrap();
            team.picture(time::now()).members[at].standing()
        })
    }

    fn sees(&mut self, id: impl Into<ElementId>) -> bool {
        let id = id.into();
        self.cx.update(|window, _| window.try_find(id).is_some())
    }

    fn click(&mut self, id: impl Into<ElementId>) {
        let id = id.into();
        self.cx.update(|window, cx| window.click(id, cx));
        self.rest();
    }

    fn press(&mut self, key: &str) {
        keys::press(self.cx, key);
        self.rest();
    }

    fn cue(&mut self, times: usize) {
        for _ in 0..times {
            self.cx.update(|_, cx| {
                let stage = stage::current(cx).expect("a scene is set");
                assert!(stage.update(cx, |stage, cx| stage.cue(cx)));
            });
            frame(self.cx);
        }
    }

    fn label(&mut self, id: impl Into<ElementId>) -> String {
        let id = id.into();
        let label = |window: &mut Window| window.find(id).label().unwrap_or_default().to_owned();
        self.cx.update(|window, _| label(window))
    }

    fn sees_words(&mut self, label: &str) -> bool {
        let seen = |window: &mut Window| window.try_find_by_label(label).is_some();
        self.cx.update(|window, _| seen(window))
    }

    fn glance(&mut self) -> (usize, bool) {
        self.team.read_with(self.cx, TeamView::at_a_glance)
    }

    fn question(&mut self) -> EventId {
        let id = self.shown();
        self.cockpit.read_with(self.cx, |cockpit, _| {
            let told = cockpit.state().timeline(id).unwrap();
            told.awaiting_user().unwrap().key()
        })
    }

    fn leave_the_chat_unrested(&mut self) {
        let id = self.shown();
        let first = self.cockpit.read_with(self.cx, |cockpit, _| {
            cockpit.state().timeline(id).unwrap().items()[0].key()
        });
        let session = self
            .shell
            .read_with(self.cx, |shell, _| shell.session().clone());
        session.update(self.cx, |session, cx| assert!(session.go_to(first, cx)));
        frame(self.cx);
        frame(self.cx);
    }

    fn leave_the_end(&mut self) {
        self.leave_the_chat_unrested();
        self.rest();
    }

    fn tab(&mut self) -> PanelTab {
        self.cockpit
            .read_with(self.cx, |cockpit, _| cockpit.panel_tab())
    }

    fn opened(&mut self) -> Option<Option<EventId>> {
        self.team.read_with(self.cx, |team, _| team.opened())
    }

    fn wakeups(&mut self) -> (Rc<Cell<usize>>, Subscription) {
        let count = Rc::new(Cell::new(0));
        let heard = Rc::clone(&count);
        let team = self.team.clone();
        let watching = self
            .cx
            .update(|_, cx| cx.observe(&team, move |_, _| heard.set(heard.get() + 1)));
        (count, watching)
    }
}

#[gpui_kit::test]
fn a_session_without_a_team_has_no_tab_for_it(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    assert_eq!(set.tab(), PanelTab::Team);
    let other = set.cockpit.read_with(set.cx, |cockpit, _| {
        assert_eq!(cockpit.panel_tabs().count(), 4);
        let state = cockpit.state();
        let alone = |id: &SessionId| state.team(*id).is_none();
        state.sessions().iter().map(|it| it.id).find(alone).unwrap()
    });
    set.cockpit
        .update(set.cx, |cockpit, cx| cockpit.open_session(other, cx));
    set.rest();
    assert_eq!(set.tab(), PanelTab::Changes);
    let tabs = |cockpit: &Cockpit, _: &_| cockpit.panel_tabs().count();
    assert_eq!(set.cockpit.read_with(set.cx, tabs), 3);
    assert!(!set.sees(ids::TEAM));
}

#[gpui_kit::test]
fn a_member_opens_with_its_report_and_leads_to_the_chat(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let storage = set.key(0);
    assert!(!set.sees(ids::TEAM_PAGE));
    set.click(ids::team_member(Some(storage)));
    assert!(set.sees(ids::TEAM_PAGE));
    assert!(set.sees(ids::team_file("lib/receipts/receipt_store.dart")));
    assert!(set.sees(ids::TEAM_CHANGES));

    set.click(ids::TEAM_IN_CHAT);
    let unfolded = set.shell.read_with(set.cx, |shell, cx| {
        shell.session().read(cx).is_expanded(storage)
    });
    assert!(unfolded, "its block in the chat is open");
    assert!(set.sees(ids::subagent(storage)), "and it is in sight");

    set.click(ids::TEAM_BACK);
    assert_eq!(set.opened(), None);
}

#[gpui_kit::test]
fn the_chat_leads_to_the_team_while_it_is_out_of_sight(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    assert!(!set.sees(ids::SESSION_TEAM), "it is beside the chat");
    set.press("cmd-shift-g");
    assert_eq!(set.tab(), PanelTab::Changes);
    assert!(set.sees(ids::SESSION_TEAM));
    set.click(ids::SESSION_TEAM);
    assert_eq!(set.tab(), PanelTab::Team);
    set.press("cmd-shift-g");
    set.press("cmd-shift-t");
    assert_eq!(set.tab(), PanelTab::Team);
    set.click(ids::team_member(None));
    set.press("escape");
    assert_eq!(set.opened(), None, "the key brought the keyboard along");
}

#[gpui_kit::test]
fn the_team_is_walked_without_a_mouse(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let form = set.key(1);
    set.press("cmd-shift-t");
    set.press("down");
    set.press("down");
    set.press("enter");
    assert_eq!(set.opened(), Some(Some(form)));
    set.press("left");
    set.press("home");
    set.press("enter");
    assert_eq!(set.opened(), Some(None), "the main agent is the first row");
}

#[gpui_kit::test]
fn a_file_of_two_agents_is_named_and_opens_its_changes(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let shared = ids::team_file("lib/expenses/expense.dart");
    assert!(set.sees(shared.clone()));
    set.click(shared);
    assert_eq!(set.tab(), PanelTab::Changes);
}

#[gpui_kit::test]
fn a_question_the_chat_shows_is_only_pointed_to(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    set.cue(2);
    set.rest();
    let card = set.question();
    assert!(set.sees(ids::permission_card(card)));
    assert!(!set.sees(ids::team_ask(card, "card")), "one Allow, not two");
    let form = set.key(1);
    set.click(ids::team_member(Some(form)));
    assert_eq!(set.opened(), None, "the row leads to the card, not away");
    let allow = ids::permission_action(card, "allow");
    let led = set.cx.update(|window, _| window.find(allow).focused());
    let card_has_it = set.cx.update(|window, cx| window.focused(cx).is_some());
    assert!(
        led == Some(true) || card_has_it,
        "the keyboard is in the card"
    );
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(3), set.cx);
    assert!(count.get() <= 3 * BEATS + 5, "{} in 3 s", count.get());
}

#[gpui_kit::test]
fn a_question_out_of_sight_is_asked_beside_until_it_is_back(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, NARROW, cx);
    set.cue(2);
    set.rest();
    let card = set.question();
    set.leave_the_end();
    assert!(set.sees(ids::team_ask(card, "card")));
    let form = ids::team_member(Some(set.key(1)));
    let request = "flutter pub add image_cropper";
    assert!(!set.label(form.clone()).contains(request), "once is enough");
    set.click(ids::team_ask(card, "chat"));
    assert!(
        !set.sees(ids::team_ask(card, "card")),
        "it is in sight again"
    );
    assert!(set.label(form).contains(request));
}

#[gpui_kit::test]
fn a_permission_is_answered_from_the_team(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, NARROW, cx);
    set.cue(2);
    assert_eq!(set.standing(1), Standing::AsksYou);
    let card = set.question();
    set.leave_the_chat_unrested();
    let mut heard = set.bus.subscribe();
    let allow = ids::team_ask(card, "Allow");
    set.cx.update(|window, cx| window.click(allow.clone(), cx));
    set.cx.run_until_parked();
    assert!(heard.try_recv().is_none(), "it had only just come");

    set.rest();
    set.click(allow);
    let UserReply::Permission { decision, .. } = next_reply(&mut heard) else {
        panic!("not an answer to a permission");
    };
    assert_eq!(decision, PermissionDecision::AllowOnce);
}

#[gpui_kit::test]
fn the_work_can_be_played_again_and_left_at_any_moment(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let verifier = set.key(3);
    set.click(ids::TEAM_REPLAY);
    let replays = |team: &TeamView, _: &_| team.is_a_replay();
    assert!(set.team.read_with(set.cx, replays));
    assert!(set.sees(ids::TEAM_FILM_TRACK));
    assert!(
        !set.sees(ids::team_member(Some(verifier))),
        "it was called later"
    );
    live_for(Duration::from_secs(15), set.cx);
    set.rest();
    assert!(set.sees(ids::team_member(Some(verifier))));
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(1), set.cx);
    assert_eq!(count.get(), 0, "a film that is over stands still");

    set.click(ids::TEAM_FILM_CLOSE);
    assert!(!set.team.read_with(set.cx, replays));
    assert!(!set.sees(ids::TEAM_FILM_TRACK));
}

#[gpui_kit::test]
fn a_team_at_work_keeps_the_beat_of_the_chat_and_one_at_rest_wakes_nothing(
    cx: &mut TestAppContext,
) {
    let mut set = set(Scene::Team, WIDE, cx);
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(4), set.cx);
    assert!(count.get() <= 4 * BEATS + 5, "{} in 4 s", count.get());

    let left = set
        .cx
        .update(|_, cx| stage::current(cx).unwrap().read(cx).cues_left());
    set.cue(left);
    set.rest();
    let id = set.shown();
    let status = set.cockpit.read_with(set.cx, |cockpit, _| {
        cockpit.state().session(id).unwrap().agent_status
    });
    assert_eq!(status, AgentStatus::ReadyForReview);
    assert!(set.sees(ids::TEAM_FOUND), "what the check found is told");
    count.set(0);
    live_for(Duration::from_secs(3), set.cx);
    assert_eq!(count.get(), 0);
}

#[gpui_kit::test]
fn with_reduced_motion_a_team_at_work_wakes_nothing(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    set.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    live_for(Duration::from_secs(2), set.cx);
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(3), set.cx);
    assert_eq!(count.get(), 0);
}

#[gpui_kit::test]
fn fifteen_agents_and_one_fit_a_narrow_window(cx: &mut TestAppContext) {
    let mut set = set(Scene::TeamCrowd, NARROW, cx);
    let main = ids::team_member(None);
    assert!(set.sees(main.clone()));
    let within = set.cx.update(|window, _| {
        let row = window.find(main).bounds();
        row.right() <= window.viewport_size().width && row.size.width > px(300.)
    });
    assert!(within);
    for _ in 0..20 {
        set.team.update(set.cx, |_, cx| cx.notify());
    }
    set.rest();
    let (last, nested) = (set.key(14), set.key(5));
    set.press("cmd-shift-t");
    set.press("end");
    set.press("up");
    set.press("enter");
    assert_eq!(set.opened(), Some(Some(last)));
    set.press("escape");
    set.press("home");
    for _ in 0..3 {
        set.press("down");
    }
    set.press("enter");
    assert_eq!(
        set.opened(),
        Some(Some(nested)),
        "whoever was called by another stands under it"
    );
}

#[gpui_kit::test]
fn the_tab_counts_who_works_and_in_amber_only_who_needs_you(cx: &mut TestAppContext) {
    let mut crowd = set(Scene::TeamCrowd, WIDE, cx);
    assert_eq!(crowd.glance(), (6, false), "three of nine only wait");
    let under_the_chat = crowd.label(ids::SESSION_THINKING);
    assert_eq!(under_the_chat, "6 subagents working, 3 waiting");
}

#[gpui_kit::test]
fn an_open_question_is_all_that_is_counted_in_amber(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    assert_eq!(set.glance(), (3, false));
    set.cue(2);
    set.rest();
    assert_eq!(set.glance(), (1, true));
}

#[gpui_kit::test]
fn the_chat_and_the_team_tell_the_same_time_of_an_agent(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let left = set
        .cx
        .update(|_, cx| stage::current(cx).unwrap().read(cx).cues_left());
    set.cue(left);
    set.rest();
    for at in 0..4 {
        let key = set.key(at);
        let in_the_chat = set.label(ids::subagent_spent(key));
        assert_eq!(set.label(ids::team_spent(Some(key))), in_the_chat);
    }
    let first = ids::team_spent(Some(set.key(0)));
    assert_eq!(set.label(first), "1m 24s");
}

#[gpui_kit::test]
fn a_replay_is_led_by_the_time_line_and_the_chat_steps_back(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let verifier = set.key(3);
    set.click(ids::TEAM_REPLAY);
    let at = |share: f32, set: &mut Set<'_>| {
        set.cx.update(|window, cx| {
            let track = window.find(ids::TEAM_FILM_TRACK).bounds();
            let place = point(track.size.width * share, px(20.));
            window.click_at(ids::TEAM_FILM_TRACK, place, cx);
        });
        set.rest();
    };
    at(0.99, &mut set);
    assert!(set.sees(ids::team_member(Some(verifier))), "near the end");
    at(0.4, &mut set);
    assert!(
        !set.sees(ids::team_member(Some(verifier))),
        "before it came"
    );
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(2), set.cx);
    assert_eq!(count.get(), 0, "it stands where it was put");
}

#[gpui_kit::test]
fn a_message_and_its_dot_on_the_bar_are_one_thing(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let id = set.shown();
    let word = set.cockpit.read_with(set.cx, |cockpit, _| {
        let picture = cockpit.state().team(id).unwrap().picture(time::now());
        let said = picture.words.iter();
        let mut said = said.filter(|word| word.kind == WordKind::Report);
        said.next().unwrap().id()
    });
    let lit = |team: &TeamView, _: &_| team.lit();
    assert_eq!(set.team.read_with(set.cx, lit), None);
    set.cx
        .update(|window, cx| window.hover(ids::team_said(word), cx));
    set.rest();
    assert_eq!(set.team.read_with(set.cx, lit), Some(word));
}

#[gpui_kit::test]
fn what_is_done_folds_in_a_low_window_and_opens_without_a_mouse(cx: &mut TestAppContext) {
    let mut set = set(Scene::TeamCrowd, NARROW, cx);
    let done = set.key(0);
    assert!(!set.sees(ids::team_member(Some(done))));
    assert!(set.sees_words("2 done"));
    set.press("cmd-shift-t");
    set.press("home");
    set.press("down");
    set.press("enter");
    assert!(set.sees(ids::team_member(Some(done))));
}

#[gpui_kit::test]
fn an_open_team_asks_for_no_more_frames_than_the_chat_beside_it(cx: &mut TestAppContext) {
    let set = set(Scene::TeamCrowd, WIDE, cx);
    let woke = watch(&set.shell, set.cx);
    live_for(Duration::from_secs(2), set.cx);
    assert!(woke.frames() <= 2 * BEATS + 2, "{} frames", woke.frames());
}

#[gpui_kit::test]
fn the_last_message_opens_into_all_of_them_and_back(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    assert!(!set.sees(ids::TEAM_FEED), "one line is enough");
    set.click(ids::TEAM_LAST);
    assert!(set.sees(ids::TEAM_FEED));
    assert!(set.sees(ids::TEAM_FILTER));
    set.press("cmd-shift-t");
    set.press("end");
    set.press("enter");
    assert!(!set.sees(ids::TEAM_FEED));
}

#[gpui_kit::test]
fn a_long_report_of_the_check_does_not_bury_the_list(cx: &mut TestAppContext) {
    let mut set = set(Scene::TeamLong, NARROW, cx);
    let left = set
        .cx
        .update(|_, cx| stage::current(cx).unwrap().read(cx).cues_left());
    set.cue(left);
    set.rest();
    let last = ids::team_member(Some(set.key(3)));
    let (found, row, window) = set.cx.update(|window, _| {
        let found = window.find(ids::TEAM_FOUND).bounds();
        let row = window.find(last).bounds();
        (found, row, window.viewport_size())
    });
    assert!(found.size.height < px(110.), "{:?}", found.size.height);
    assert!(row.bottom() < window.height, "the last agent is in sight");
}

#[gpui_kit::test]
fn the_frame_of_the_keyboard_comes_only_with_a_key_that_walks(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let walks = |team: &TeamView, _: &_| team.is_walked();
    set.press("cmd-shift-t");
    assert!(!set.team.read_with(set.cx, walks), "it was only opened");
    set.press("down");
    assert!(set.team.read_with(set.cx, walks));
    set.click(ids::TEAM_LAST);
    assert!(!set.team.read_with(set.cx, walks), "the mouse took over");
}
