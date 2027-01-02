mod fit;
mod keys;
mod told;

use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, PlanUsage, TaskSession, time};
use ade_git::{ChangeKind, FileDiff, Snapshot};
use ade_ui::Shell;
use ade_ui::cockpit::{CenterView, Cockpit, GitView};
use chrono::TimeDelta;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, Subscription, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::bind;
use crate::support::wakeups::{let_cards_rest, pass};
use crate::support::{feed, open, open_session, project, session};

pub(super) const BRANCH: &str = "feature/uneven-splits";

pub(super) struct Desk<'a> {
    pub(super) shell: Entity<Shell>,
    pub(super) cockpit: Entity<Cockpit>,
    pub(super) chat: TaskSession,
    pub(super) asks: TaskSession,
    drawn: Rc<Cell<usize>>,
    _counts: Subscription,
    pub(super) cx: &'a mut VisualTestContext,
}

pub(super) fn plan(five_hours: u8) -> PlanUsage {
    PlanUsage {
        five_hour_percent: Some(five_hours),
        weekly_percent: Some(12),
        five_hour_resets_at: Some(time::now() + TimeDelta::hours(2)),
        weekly_resets_at: None,
    }
}

pub(super) fn git(root: &Path, added: u32, ahead: u32) -> GitView {
    let file = FileDiff {
        path: "lib/bill.dart".to_owned(),
        old_path: None,
        kind: ChangeKind::Modified,
        staged: false,
        added,
        removed: 9,
        binary: false,
        too_large: false,
        not_here: false,
        stamp: None,
        hunks: Vec::new(),
    };
    GitView {
        snapshot: Snapshot {
            root: root.to_owned(),
            branch: Some(BRANCH.to_owned()),
            head: Some("3f9c2ab".to_owned()),
            committed_at: None,
            elsewhere: ade_git::Elsewhere::default(),
            upstream: Some("origin/feature".to_owned()),
            ahead,
            behind: 0,
            files: Vec::new(),
        },
        files: vec![file],
        base: Some("main".to_owned()),
        unmerged: 0,
        is_counted: true,
        remote: true,
        server: Some("GitHub"),
        repo: None,
        under_way: None,
        merging: None,
        made: Vec::new(),
        earlier: Vec::new(),
    }
}

pub(super) fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    let cockpit = bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let mut chat = session(&harbor, "Uneven splits", AgentStatus::Working);
    chat.project_root = "/work/uneven".into();
    chat.plan = Some(plan(41));
    let asks = session(&harbor, "Coupons", AgentStatus::NeedsYou);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(asks.clone())),
        BusEvent::Session(Arc::new(chat.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, chat.id);
    let root = chat.project_root.clone();
    cockpit.update(cx, |cockpit, cx| {
        cockpit.show_git(root.clone(), git(&root, 61, 1), cx);
    });
    let drawn = Rc::new(Cell::new(0));
    let bar = shell.read_with(cx, |shell, _| shell.bar().clone());
    let seen = Rc::clone(&drawn);
    let counts = cx.update(|_, cx| cx.observe(&bar, move |_, _| seen.set(seen.get() + 1)));
    let mut desk = Desk {
        shell,
        cockpit,
        chat,
        asks,
        drawn,
        _counts: counts,
        cx,
    };
    desk.rests();
    desk
}

impl Desk<'_> {
    fn rests(&mut self) {
        let_cards_rest(self.cx);
        pass(60, self.cx);
    }

    fn drawn_after(&mut self, change: impl FnOnce(&mut Self)) -> usize {
        self.rests();
        self.drawn.set(0);
        change(self);
        self.cx.run_until_parked();
        self.drawn.get()
    }

    fn says(&mut self, id: &'static str) -> String {
        self.cx.update(|window, _| {
            let texts = texts(window).into_iter();
            let own = texts.filter(|text| text.path().contains(&ElementId::from(id)));
            let own: Vec<String> = own.map(|text| text.text().to_string()).collect();
            own.join(" ")
        })
    }

    fn spoken(&mut self, id: &'static str) -> String {
        self.cx.update(|window, _| {
            let found = window.find(id);
            found.label().map(ToString::to_string).unwrap_or_default()
        })
    }

    fn shows(&mut self, id: &'static str) -> bool {
        self.cx
            .update(|window, _| window.try_find(id).is_some_and(|it| it.visible()))
    }

    fn edits(&mut self, added: u32) {
        let root = self.chat.project_root.clone();
        self.cockpit.update(self.cx, |cockpit, cx| {
            cockpit.show_git(root.clone(), git(&root, added, 1), cx);
        });
    }

    fn turns(&mut self, turn: impl FnOnce(&mut TaskSession)) {
        turn(&mut self.chat);
        self.chat.touch();
        self.chat.updated_at += TimeDelta::milliseconds(5);
        let event = BusEvent::Session(Arc::new(self.chat.clone()));
        feed(&self.shell, self.cx, vec![event]);
    }

    fn view(&mut self) -> CenterView {
        self.cockpit.read_with(self.cx, |cockpit, _| cockpit.view())
    }
}
