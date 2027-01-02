use ade_core::SessionId;
use ade_ui::cockpit::PanelTab;
use ade_ui::terminals::{Preset, TabId};
use ade_ui::{Shell, ids, shortcuts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use crate::support;
use crate::support::failing::{Desk, Stage, shows};
use crate::support::frame;
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};

const RESTS: &str = "start; rest\n";
const TERMINAL: usize = 2;

fn in_a_chat<'a>(
    stage: &Stage,
    cx: &'a mut TestAppContext,
) -> (Desk, SessionId, &'a mut VisualTestContext) {
    let (desk, cx) = stage.opens(cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    pass(UNTIL_IT_STANDS, cx);
    (desk, id, cx)
}

fn picks_the_terminal(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.within(ids::PANEL_TABS).click(TERMINAL, cx));
    frame(cx);
}

fn laid_out(desk: &Desk, id: SessionId, cx: &mut VisualTestContext) -> Vec<String> {
    desk.cockpit.read_with(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().read(cx);
        let tabs = terminals.laid_out(id);
        tabs.iter().map(|tab| tab.name.clone()).collect()
    })
}

fn in_front(desk: &Desk, id: SessionId, cx: &mut VisualTestContext) -> Option<(TabId, bool)> {
    desk.cockpit.read_with(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().read(cx);
        terminals.active(id).map(|tab| (tab.id, tab.agent))
    })
}

fn agents(desk: &Desk, id: SessionId, cx: &mut VisualTestContext) -> TabId {
    desk.cockpit.read_with(cx, |cockpit, cx| {
        cockpit.terminals().read(cx).agent(id).unwrap().id
    })
}

fn place(desk: &Desk, cx: &mut VisualTestContext) -> (bool, PanelTab, bool) {
    desk.cockpit.read_with(cx, |cockpit, _| {
        (
            cockpit.panel_shown(),
            cockpit.panel_tab(),
            cockpit.terminal_maximized(),
        )
    })
}

fn with_keys(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(shell, window, cx);
    });
}

#[gpui_kit::test]
fn the_terminal_tab_holds_a_shell_and_not_the_chats_agent(cx: &mut TestAppContext) {
    let stage = Stage::new(RESTS);
    let (desk, id, cx) = in_a_chat(&stage, cx);
    let agent = agents(&desk, id, cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Terminal, cx));
    frame(cx);
    assert!(shows(ids::TERMINAL_OPEN_SHELL, cx), "nothing is open yet");
    assert!(!shows(ids::terminal_tab(agent.value()), cx));

    picks_the_terminal(cx);
    assert_eq!(laid_out(&desk, id, cx), ["Terminal"]);
    let (shell, is_agent) = in_front(&desk, id, cx).unwrap();
    assert!(!is_agent);
    assert!(shows(ids::terminal_tab(shell.value()), cx));
    assert!(!shows(ids::terminal_tab(agent.value()), cx));

    picks_the_terminal(cx);
    assert_eq!(laid_out(&desk, id, cx), ["Terminal"], "one is enough");

    desk.cockpit.update(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().clone();
        terminals.update(cx, |terminals, cx| terminals.close(id, shell, cx));
    });
    frame(cx);
    assert_eq!(in_front(&desk, id, cx), None);
    assert!(shows(ids::TERMINAL_OPEN_SHELL, cx));
    let still_runs = desk.cockpit.read_with(cx, |cockpit, cx| {
        cockpit.terminals().read(cx).running_agent(id, cx).is_some()
    });
    assert!(still_runs, "the chat goes on");
}

#[gpui_kit::test]
fn a_new_session_never_begins_beside_an_empty_terminal(cx: &mut TestAppContext) {
    let stage = Stage::new(RESTS);
    let (desk, first, cx) = in_a_chat(&stage, cx);
    with_keys(&desk.shell, cx);
    picks_the_terminal(cx);
    assert_eq!(place(&desk, cx).1, PanelTab::Terminal);

    let second = desk.begins(stage.folder.path(), cx);
    frame(cx);
    assert_eq!(place(&desk, cx), (true, PanelTab::Changes, false));
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.toggle_panel(cx);
        cockpit.toggle_panel(cx);
    });
    assert_eq!(place(&desk, cx).1, PanelTab::Changes);

    support::open_session(&desk.shell, cx, first);
    assert_eq!(place(&desk, cx).1, PanelTab::Terminal, "his shell is there");
    support::open_session(&desk.shell, cx, second);
    assert_eq!(place(&desk, cx).1, PanelTab::Changes);

    cx.simulate_keystrokes("ctrl-`");
    frame(cx);
    assert_eq!(place(&desk, cx), (true, PanelTab::Terminal, false));
    assert_eq!(laid_out(&desk, second, cx), ["Terminal"]);
}

#[gpui_kit::test]
fn the_key_of_the_terminal_opens_a_shell_to_type_in(cx: &mut TestAppContext) {
    let stage = Stage::new(RESTS);
    let (desk, id, cx) = in_a_chat(&stage, cx);
    with_keys(&desk.shell, cx);
    cx.simulate_keystrokes("ctrl-`");
    frame(cx);
    assert_eq!(place(&desk, cx), (true, PanelTab::Terminal, false));
    assert_eq!(laid_out(&desk, id, cx), ["Terminal"]);
    let types_there = cx.update(|window, cx| desk.cockpit.read(cx).types_in_a_terminal(window, cx));
    assert!(types_there);
}

#[gpui_kit::test]
fn the_agents_screen_comes_when_called_and_leaves_as_it_came(cx: &mut TestAppContext) {
    let stage = Stage::new(RESTS);
    let (desk, id, cx) = in_a_chat(&stage, cx);
    let agent = agents(&desk, id, cx);
    let before = place(&desk, cx);
    cx.update(|window, cx| {
        let cockpit = desk.cockpit.clone();
        assert!(cockpit.update(cx, |cockpit, cx| cockpit.open_agent_terminal(window, cx)));
    });
    frame(cx);
    assert_eq!(in_front(&desk, id, cx), Some((agent, true)));
    assert!(place(&desk, cx).2, "in the place of the chat");

    cx.update(|window, cx| window.click(ids::TERMINAL_MAXIMIZE, cx));
    frame(cx);
    assert_eq!(in_front(&desk, id, cx), None);
    assert_eq!(place(&desk, cx), before);
    cx.update(|window, cx| window.input("fix the total", cx));
    frame(cx);
    let written = support::agent::written(&desk.shell, cx);
    assert_eq!(written, "fix the total", "the keyboard came back too");
}

#[gpui_kit::test]
fn a_person_who_takes_a_shell_sends_the_agents_screen_away(cx: &mut TestAppContext) {
    let stage = Stage::new(RESTS);
    let (desk, id, cx) = in_a_chat(&stage, cx);
    picks_the_terminal(cx);
    let shell = in_front(&desk, id, cx).unwrap();
    let calls = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            desk.cockpit
                .update(cx, |cockpit, cx| cockpit.show_agent_terminal(window, cx));
        });
        frame(cx);
        assert_eq!(laid_out(&desk, id, cx), ["Claude Code", "Terminal"]);
    };
    calls(cx);
    cx.update(|window, cx| window.click(ids::terminal_tab(shell.0.value()), cx));
    frame(cx);
    assert_eq!(laid_out(&desk, id, cx), ["Terminal"]);
    assert_eq!(in_front(&desk, id, cx), Some(shell));

    calls(cx);
    picks_the_terminal(cx);
    assert_eq!(laid_out(&desk, id, cx), ["Terminal"]);

    calls(cx);
    let known = desk.session(id, cx);
    cx.update(|window, cx| {
        desk.cockpit.update(cx, |cockpit, cx| {
            let terminals = cockpit.terminals().clone();
            terminals.update(cx, |terminals, cx| {
                terminals.open_preset(&known, Preset::Shell, window, cx);
            });
        });
    });
    frame(cx);
    assert_eq!(laid_out(&desk, id, cx), ["Terminal", "Terminal 2"]);
}

#[gpui_kit::test]
fn the_terminal_behind_a_chat_keeps_a_short_history(cx: &mut TestAppContext) {
    let stage = Stage::new("start; hear; yes line | head -n 4000; echo printed; rest\n");
    let (desk, id, cx) = in_a_chat(&stage, cx);
    desk.cockpit.update(cx, |cockpit, cx| {
        let view = cockpit.terminals().read(cx).agent(id).unwrap().view.clone();
        view.update(cx, |view, cx| view.type_text("go\n", cx));
    });
    let told = |cx: &mut VisualTestContext| {
        desk.cockpit.read_with(cx, |cockpit, cx| {
            let agent = cockpit.terminals().read(cx).agent(id).unwrap();
            let view = agent.view.read(cx);
            (view.last_lines(1).unwrap_or_default(), view.history())
        })
    };
    support::wait_until(cx, "the agent to print it all", |cx| {
        told(cx).0.trim() == "printed"
    });
    assert_eq!(told(cx).1, 3_000, "the chat tells the rest");
}
