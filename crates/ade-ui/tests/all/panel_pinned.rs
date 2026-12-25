use std::fs;

use ade_core::SessionId;
use ade_ui::cockpit::{Cockpit, PanelTab};
use ade_ui::shortcuts::{NewTerminal, PanelApart, ShowChanges};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, App, Entity, Focusable as _, TestAppContext, VisualTestContext, Window, px,
    size,
};

use crate::support::agent::written;
use crate::support::keys::{bind, press};
use crate::support::review::{Desk, FILE, desk};
use crate::support::settings::typed;
use crate::support::wakeups::pass;
use crate::support::{frame, open, wait_until};

const STANDS: usize = 40;

struct Pinned<'a> {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    desk: Desk,
    other: SessionId,
    window: AnyWindowHandle,
    cx: &'a mut VisualTestContext,
}

fn turns(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.dispatch_action(Box::new(PanelApart), cx));
    pass(STANDS, cx);
}

fn an_edit(cx: &mut TestAppContext) -> (Entity<Shell>, Desk, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    bind(&shell, cx);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    (shell, desk, cx)
}

fn pinned(cx: &mut TestAppContext) -> Pinned<'_> {
    let (shell, desk, cx) = an_edit(cx);
    let other = desk.start_another(cx);
    desk.open(desk.session, cx);
    turns(cx);
    let window = shell.read_with(cx, |shell, _| shell.panel_window());
    let window = window.expect("the panel has a window");
    let cockpit = desk.cockpit.clone();
    cockpit.update(cx, |cockpit, cx| {
        cockpit.keep_the_panel_with(Some(desk.session), cx);
        cockpit.open_session(other, cx);
    });
    pass(STANDS, cx);
    Pinned {
        shell,
        cockpit,
        desk,
        other,
        window,
        cx,
    }
}

impl Pinned<'_> {
    fn there<R>(&mut self, does: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        let done = self.window.update(self.cx, |_, window, cx| {
            window.render_frame(cx);
            let done = does(window, cx);
            window.render_frame(cx);
            done
        });
        pass(3, self.cx);
        done.expect("the window of the panel is open")
    }

    fn stays(&mut self) -> bool {
        let session = self.desk.session;
        self.cockpit.read_with(self.cx, |cockpit, _| {
            cockpit.panel_stays_with() == Some(session) && cockpit.selected() == Some(self.other)
        })
    }

    fn types_in_the_terminal_of(&mut self, session: SessionId) -> bool {
        let terminals = self
            .cockpit
            .read_with(self.cx, |cockpit, _| cockpit.terminals().clone());
        self.there(|window, cx| {
            let tab = terminals.read(cx).active(session);
            tab.is_some_and(|tab| tab.view.focus_handle(cx).is_focused(window))
        })
    }
}

#[gpui_kit::test]
fn a_comment_from_a_pinned_panel_waits_in_the_draft_of_its_own_session(cx: &mut TestAppContext) {
    let mut set = pinned(cx);
    let session = set.desk.session;
    let panel = set.shell.read_with(set.cx, |shell, _| {
        shell.panel_in_its_window().cloned().unwrap()
    });
    set.there(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.comment_on(session, FILE.to_owned(), 2, false, window, cx);
        });
        window.render_frame(cx);
        window.input("why two?", cx);
        window.render_frame(cx);
        window.click(ids::COMMENT_SEND, cx);
    });
    let words = format!("@{FILE}:2 why two?");
    assert_eq!(written(&set.shell, set.cx), "", "the open chat is another");
    let kept = set.shell.read_with(set.cx, |shell, cx| {
        shell.session().read(cx).draft_of(session, cx)
    });
    assert_eq!(kept.as_deref(), Some(words.as_str()));
    set.desk.open(session, set.cx);
    assert_eq!(written(&set.shell, set.cx), words);
}

#[gpui_kit::test]
fn a_button_of_a_pinned_panel_opens_the_terminal_of_its_own_folder(cx: &mut TestAppContext) {
    let mut set = pinned(cx);
    let session = set.desk.session;
    let head = set.desk.repo.git(&["rev-parse", "HEAD"]);
    fs::write(
        set.desk.repo.root.join(".git/CHERRY_PICK_HEAD"),
        head + "\n",
    )
    .unwrap();
    let root = set.desk.repo.root.clone();
    set.cockpit
        .update(set.cx, |cockpit, cx| cockpit.refresh_git(&root, cx));
    set.desk.wait_for(set.cx, "the picking under way", |view| {
        view.under_way.is_some()
    });
    set.there(|window, cx| window.click(ids::CHANGES_OPEN_PR, cx));
    assert!(set.stays());
    let tab = set
        .cockpit
        .read_with(set.cx, |cockpit, _| cockpit.panel_tab());
    assert_eq!(tab, PanelTab::Terminal);
    assert!(set.types_in_the_terminal_of(session));

    set.there(|window, cx| window.dispatch_action(Box::new(ShowChanges), cx));
    assert!(set.stays(), "a tab is no other session");
    let count = |set: &mut Pinned<'_>, id| {
        set.cockpit.read_with(set.cx, |cockpit, cx| {
            cockpit.terminals().read(cx).tabs(id).len()
        })
    };
    let before = count(&mut set, session);
    set.there(|window, cx| window.dispatch_action(Box::new(NewTerminal), cx));
    assert!(set.stays());
    assert_eq!(count(&mut set, session), before + 1);
}

#[gpui_kit::test]
fn a_file_named_by_a_pinned_panel_is_looked_for_in_its_own_session(cx: &mut TestAppContext) {
    let mut set = pinned(cx);
    let session = set.desk.session;
    set.cockpit.update(set.cx, |cockpit, cx| {
        cockpit.open_drawn_file(session, FILE, cx);
    });
    pass(3, set.cx);
    assert!(set.stays());
    let is_there = set.there(|window, _| window.try_find(ids::changed_file(FILE)).is_some());
    assert!(is_there);
}

#[gpui_kit::test]
fn the_shortcut_of_the_terminal_types_in_the_window_of_the_panel(cx: &mut TestAppContext) {
    let mut set = pinned(cx);
    press(set.cx, "ctrl-`");
    pass(3, set.cx);
    let other = set.other;
    assert!(set.types_in_the_terminal_of(other));
}

#[gpui_kit::test]
fn what_is_written_in_the_panel_goes_with_it_and_comes_back(cx: &mut TestAppContext) {
    let (shell, desk, cx) = an_edit(cx);
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);
    turns(cx);
    turns(cx);
    turns(cx);
    let window = shell
        .read_with(cx, |shell, _| shell.panel_window())
        .unwrap();
    window
        .update(cx, |_, window, cx| {
            window.render_frame(cx);
            window.click(ids::CHANGES_COMMIT, cx);
        })
        .unwrap();
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    let subject = desk.repo.git(&["log", "-1", "--format=%s"]);
    assert_eq!(subject, "Reword the notes");
    wait_until(cx, "git to finish", |cx| !desk.busy(cx));
    frame(cx);
}
