use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    Ability, AgentStatus, Asked, AskedKind, BusEvent, BusRecv, BusSubscription, Can, Cause,
    EventBus, Guest, GuestCommand, GuestTrouble, GuestWish, PermissionDecision, Project, SessionId,
    Setting, SettingChoice, SettingKind, TaskSession, TraceKind, TracePayload, Trouble, UserReply,
    time,
};
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::{Shell, ids, shortcuts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::keys::bind;
use crate::support::pointer::bounds;
use crate::support::wakeups::let_cards_rest;
use crate::support::{cockpit, feed, frame, later, open_on, open_session, project, trace};

const NAME: &str = "Gemini CLI";
const BY_ABILITY: [(Ability, &str); 5] = [
    (Ability::PicksAMode, ids::COMPOSER_CHOICES),
    (Ability::PicksAModel, ids::COMPOSER_CHOICES),
    (Ability::PicksAnEffort, ids::COMPOSER_CHOICES),
    (Ability::Compacts, ids::BAR_COMPACT),
    (Ability::GoesOnAfterItsEnd, ids::SESSION_RESUME),
];

struct Desk<'a> {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    heard: BusSubscription,
    id: SessionId,
    cx: &'a mut VisualTestContext,
}

impl<'a> Desk<'a> {
    fn with(guest: Guest, cx: &'a mut TestAppContext) -> Self {
        let bus = EventBus::default();
        let heard = bus.subscribe();
        let (shell, cx) = open_on(cx, &bus);
        let project = project("harbor_app");
        let mut session = TaskSession::new("Round the total", "", project.root.clone())
            .with_project(project.id)
            .with_guest(guest);
        session.heard_at = Some(time::now());
        session.agent_status = AgentStatus::Idle;
        let id = session.id;
        let events = vec![
            BusEvent::Project(Arc::new(Project::clone(&project))),
            BusEvent::Session(Arc::new(session)),
        ];
        feed(&shell, cx, events);
        open_session(&shell, cx, id);
        let cockpit = cockpit(&shell, cx);
        Self {
            shell,
            cockpit,
            heard,
            id,
            cx,
        }
    }

    fn session(&mut self) -> TaskSession {
        let id = self.id;
        self.cockpit.read_with(self.cx, |cockpit, _| {
            TaskSession::clone(cockpit.state().session(id).unwrap())
        })
    }

    fn changes(&mut self, edit: impl FnOnce(&mut TaskSession)) {
        let mut session = self.session();
        edit(&mut session);
        session.touch();
        session.updated_at += chrono::Duration::milliseconds(5);
        feed(
            &self.shell,
            self.cx,
            vec![BusEvent::Session(Arc::new(session))],
        );
    }

    fn learns(&mut self, can: Can) {
        self.changes(|session| session.guest.as_mut().unwrap().can.learns(can));
    }

    fn shows(&mut self, id: &'static str) -> bool {
        bounds(self.cx, id).is_some()
    }

    fn label(&mut self, id: &'static str) -> String {
        self.cx
            .update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
    }

    fn wishes(&mut self) -> Vec<GuestWish> {
        let mut found = Vec::new();
        while let Some(heard) = self.heard.try_recv() {
            if let BusRecv::Event(BusEvent::Guest(ask)) = heard {
                assert_eq!(ask.session, self.id);
                found.push(ask.wish.clone());
            }
        }
        found
    }

    fn says(&mut self, text: &str) {
        self.cx.update(|window, cx| {
            window.click(ids::COMPOSER, cx);
            window.input(text, cx);
            window.press("enter", cx);
        });
        frame(self.cx);
    }

    fn asks(&mut self, asked: Asked) -> gpui_kit::ElementId {
        let session = self.session();
        let card = trace(&session, TraceKind::Permission, "Bash asks to use make").with_payload(
            TracePayload::Permission {
                request_id: "1".to_owned(),
                tool: "Bash".to_owned(),
                detail: "make".to_owned(),
                asked: Some(asked),
                decision: None,
                settled: None,
            },
        );
        let always = ids::permission_action(card.id, "always");
        feed(&self.shell, self.cx, vec![BusEvent::Trace(Arc::new(card))]);
        always
    }
}

fn setting(kind: SettingKind, id: &str, names: [&str; 2]) -> Setting {
    let choice = |name: &str| SettingChoice {
        value: name.to_lowercase(),
        name: name.to_owned(),
    };
    Setting {
        id: Some(id.to_owned()),
        kind,
        name: id.to_owned(),
        now: names[0].to_lowercase(),
        choices: names.map(choice).into(),
    }
}

fn poor() -> Guest {
    Guest::named("gemini", NAME)
}

#[gpui_kit::test]
fn what_an_agent_cannot_is_nowhere_and_nothing_is_greyed_for_it(cx: &mut TestAppContext) {
    let mut desk = Desk::with(poor(), cx);
    let session = desk.session();
    for ability in Ability::ALL {
        assert_eq!(session.can(ability), ability == Ability::TalksInTheChat);
    }
    for (ability, mark) in BY_ABILITY {
        assert!(!desk.shows(mark), "{ability:?} shows {mark}");
    }
    let offered = shortcuts::commands_for(Some(&session));
    assert!(offered.iter().all(|command| command.needs.is_none()));
    let all = shortcuts::commands().len();
    assert_eq!(all - offered.len(), 7);
    assert!(desk.shows(ids::COMPOSER_PLUS) && desk.shows(ids::COMPOSER_SEND));
    assert!(desk.shows(ids::COMPOSER_MAY_NOT_ASK));
}

#[gpui_kit::test]
fn what_only_claude_does_is_not_offered_beside_a_message(cx: &mut TestAppContext) {
    let mut desk = Desk::with(poor(), cx);
    let session = desk.session();
    let told = trace(&session, TraceKind::Prompt, "Keep the tax in cents")
        .with_payload(TracePayload::Text {
            text: "Keep the tax in cents".to_owned(),
        })
        .finished();
    let message = told.id;
    feed(&desk.shell, desk.cx, vec![BusEvent::Trace(Arc::new(told))]);
    later(desk.cx);
    frame(desk.cx);
    desk.cx.update(|window, cx| {
        window.hover(ids::prompt(message), cx);
        window.render_frame(cx);
    });
    let sign = bounds(desk.cx, ids::rule_sign(message));
    assert!(sign.is_none(), "it keeps no rules");
    bind(&desk.shell, desk.cx);
    desk.cx
        .update(|window, cx| window.dispatch_action(Box::new(shortcuts::AskOnTheSide), cx));
    frame(desk.cx);
    assert!(!desk.shows(ids::SIDE_SHEET), "it answers nothing beside");
    desk.wishes();
    desk.says("/btw which tax");
    assert!(!desk.shows(ids::SIDE_SHEET));
    let as_written = GuestWish::Say("/btw which tax".to_owned());
    assert_eq!(desk.wishes(), [as_written]);
}

#[gpui_kit::test]
fn an_ability_that_comes_later_moves_nobody(cx: &mut TestAppContext) {
    let mut desk = Desk::with(poor(), cx);
    let mode = setting(SettingKind::Mode, "mode", ["Default", "Plan"]);
    desk.learns(Can {
        settings: vec![mode],
        ..Can::default()
    });
    assert_eq!(desk.label(ids::COMPOSER_CHOICES), "Default");
    let marks = [ids::COMPOSER_PLUS, ids::COMPOSER_MAY_NOT_ASK];
    let before = marks.map(|mark| (mark, bounds(desk.cx, mark).unwrap()));
    let begins = bounds(desk.cx, ids::COMPOSER_CHOICES).unwrap().left();
    let model = setting(SettingKind::Model, "model", ["Pro", "Flash"]);
    desk.learns(Can {
        settings: vec![model],
        commands: vec![GuestCommand {
            name: "init".to_owned(),
            about: String::new(),
        }],
        ..Can::default()
    });
    assert_eq!(desk.label(ids::COMPOSER_CHOICES), "Default · Pro");
    for (mark, stood) in before {
        assert_eq!(bounds(desk.cx, mark), Some(stood), "{mark} moved");
    }
    let choices = bounds(desk.cx, ids::COMPOSER_CHOICES).unwrap();
    assert_eq!(choices.left(), begins, "what is new comes at the end");
}

#[gpui_kit::test]
fn a_message_a_stop_and_a_choice_reach_the_agent(cx: &mut TestAppContext) {
    let mut desk = Desk::with(poor(), cx);
    desk.wishes();
    desk.says("Fix the rounding");
    assert_eq!(
        desk.wishes(),
        [GuestWish::Say("Fix the rounding".to_owned())]
    );
    desk.changes(|session| {
        session.agent_status = AgentStatus::Working;
        session.turn_started_at = Some(time::now());
    });
    assert!(desk.shows(ids::COMPOSER_STOP));
    desk.cx
        .update(|window, cx| window.click(ids::COMPOSER_STOP, cx));
    assert_eq!(desk.wishes(), [GuestWish::Stop]);
    desk.changes(|session| {
        session.agent_status = AgentStatus::Idle;
        session.turn_started_at = None;
    });
    let mode = setting(SettingKind::Mode, "mode", ["Default", "Plan"]);
    desk.learns(Can {
        settings: vec![mode],
        ..Can::default()
    });
    bind(&desk.shell, desk.cx);
    desk.cx
        .update(|window, cx| window.dispatch_action(Box::new(shortcuts::CycleMode), cx));
    frame(desk.cx);
    let chosen = GuestWish::Choose {
        setting: Some("mode".to_owned()),
        value: "plan".to_owned(),
    };
    assert_eq!(desk.wishes(), [chosen]);
    let (cockpit, id) = (desk.cockpit.clone(), desk.id);
    cockpit.update(desk.cx, |cockpit, cx| cockpit.end_session(id, cx));
    assert_eq!(desk.wishes(), [GuestWish::Close]);
}

#[gpui_kit::test]
fn a_lasting_yes_is_offered_only_when_there_is_one(cx: &mut TestAppContext) {
    let mut asked = Asked::new(AskedKind::Command, "make");
    let mut without = Desk::with(poor(), cx);
    let always = without.asks(asked.clone());
    assert!(bounds(without.cx, always).is_none());
    asked.always = vec!["Bash(make)".to_owned()];
    let mut desk = Desk::with(poor(), cx);
    let always = desk.asks(asked);
    let_cards_rest(desk.cx);
    let label = desk.cx.update(|window, _| {
        let found = window.try_find(always.clone());
        found.and_then(|found| found.label().map(str::to_owned))
    });
    assert_eq!(
        label.as_deref(),
        Some("Allow it for this session. Bash(make)"),
        "the rule is said, not only seen"
    );
    desk.cx.update(|window, cx| window.click(always, cx));
    frame(desk.cx);
    let mut answered = None;
    while let Some(heard) = desk.heard.try_recv() {
        if let BusRecv::Event(BusEvent::Reply(reply)) = heard
            && let UserReply::Permission { decision, .. } = &*reply
        {
            answered = Some(*decision);
        }
    }
    assert_eq!(answered, Some(PermissionDecision::AllowAlways));
}

#[gpui_kit::test]
fn a_dead_agent_offers_only_what_it_can(cx: &mut TestAppContext) {
    let mut desk = Desk::with(poor(), cx);
    desk.changes(|session| {
        session.prompt = "Fix the rounding".to_owned();
        session.agent_session = Some("s1".to_owned());
        session.agent_status = AgentStatus::Failed;
        let closed = GuestTrouble::Closed { code: Some(1) };
        session.trouble = Some(Trouble::new(Cause::Guest(closed)));
    });
    assert_eq!(desk.label(ids::SESSION_NOTICE_MAIN), "New session");
    desk.learns(Can {
        goes_on: true,
        ..Can::default()
    });
    assert_eq!(desk.label(ids::SESSION_NOTICE_MAIN), "Resume");
    desk.changes(|session| {
        session.trouble = Some(Trouble::new(Cause::RanUnasked).with_words("rm -r build"));
    });
    let cockpit = desk.cockpit.clone();
    cockpit.update(desk.cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Preview, cx);
    });
    frame(desk.cx);
    assert!(desk.shows(ids::SESSION_NOTICE_RAW));
    assert!(desk.shows(ids::SESSION_NOTICE_COPY));
    assert!(
        !desk.shows(ids::SESSION_NOTICE_DETAILS),
        "the command stands there"
    );
    assert_eq!(desk.label(ids::SESSION_NOTICE_MAIN), "See the changes");
    desk.cx
        .update(|window, cx| window.click(ids::SESSION_NOTICE_MAIN, cx));
    frame(desk.cx);
    assert!(!desk.shows(ids::SESSION_NOTICE_MAIN), "they are in sight");
    assert_eq!(desk.label(ids::SESSION_NOTICE_ALSO), "Resume");
    desk.changes(|session| {
        session.agent_status = AgentStatus::Done;
        session.trouble = None;
    });
    assert!(desk.shows(ids::SESSION_ENDED));
    assert_eq!(desk.label(ids::SESSION_RESUME), "Resume");
    desk.changes(|session| session.guest.as_mut().unwrap().can.goes_on = false);
    assert_eq!(desk.label(ids::SESSION_RESUME), "New session");
}

#[gpui_kit::test]
fn a_message_for_an_agent_that_still_starts_waits_and_goes_by_itself(cx: &mut TestAppContext) {
    let mut desk = Desk::with(poor(), cx);
    desk.changes(|session| session.heard_at = None);
    desk.wishes();
    desk.says("Fix the rounding");
    assert_eq!(desk.wishes(), []);
    let (shell, id) = (desk.shell.clone(), desk.id);
    let stands = shell.read_with(desk.cx, |shell, cx| {
        shell.session().read(cx).given_first(id).is_some()
    });
    assert!(stands, "it stands in the chat and waits");
    desk.changes(|session| session.heard_at = Some(time::now()));
    desk.cx.executor().advance_clock(Duration::from_secs(5));
    frame(desk.cx);
    assert_eq!(
        desk.wishes(),
        [GuestWish::Say("Fix the rounding".to_owned())]
    );
}
