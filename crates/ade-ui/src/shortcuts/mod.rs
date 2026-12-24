use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{Action, AnyWindowHandle, App, Context, Entity, KeyBinding, Window, actions};

use crate::cockpit::{Cockpit, PanelTab};
use crate::shell::Shell;
use crate::toasts::{self, Toast};
use crate::{about, command_palette, new_session, projects, quit};

mod ide;
mod menu;

pub use ide::*;
pub use menu::*;

actions!(
    usta,
    [
        Quit,
        ToggleTerminal,
        NewSession,
        OpenPalette,
        OpenSettings,
        GoHome,
        AddProject,
        TogglePanel,
        ToggleSidebar,
        ToggleCommits,
        ShowChanges,
        ShowPreview,
        ShowBoard,
        ShowAbout,
        ShowTeam,
        NextSession,
        PreviousSession,
        NextNeedsYou,
        FocusComposer,
        CycleMode,
        CycleModel,
        OpenEffort,
        StopAgent
    ]
);

const NO_TEAM: &str = "No agents work together in this session";

pub struct Command {
    pub label: &'static str,
    pub icon: IconName,
    pub keywords: &'static [&'static str],
    pub action: fn() -> Box<dyn Action>,
}

pub fn commands() -> Vec<Command> {
    fn command(
        label: &'static str,
        icon: IconName,
        keywords: &'static [&'static str],
        action: fn() -> Box<dyn Action>,
    ) -> Command {
        Command {
            label,
            icon,
            keywords,
            action,
        }
    }
    vec![
        command(
            "New session",
            IconName::SquarePen,
            &["start", "agent"],
            || Box::new(NewSession),
        ),
        command(
            "Next that needs you",
            IconName::Bell,
            &["session", "waiting", "attention", "inbox", "review"],
            || Box::new(NextNeedsYou),
        ),
        command("Next session", IconName::ArrowDown, &["switch"], || {
            Box::new(NextSession)
        }),
        command("Previous session", IconName::ArrowUp, &["switch"], || {
            Box::new(PreviousSession)
        }),
        command(
            "Write a message",
            IconName::MessageSquare,
            &["agent", "composer", "reply", "prompt", "focus"],
            || Box::new(FocusComposer),
        ),
        command(
            "Permissions",
            IconName::ShieldCheck,
            &["switch", "mode", "auto", "plan", "accept edits"],
            || Box::new(CycleMode),
        ),
        command(
            "Model",
            IconName::Cpu,
            &["switch", "opus", "sonnet", "fable", "haiku"],
            || Box::new(CycleModel),
        ),
        command(
            "Effort",
            IconName::Gauge,
            &["change", "thinking", "level"],
            || Box::new(OpenEffort),
        ),
        command(
            "Stop agent",
            IconName::Square,
            &["interrupt", "cancel", "escape"],
            || Box::new(StopAgent),
        ),
        command(
            "Changes",
            IconName::GitBranch,
            &["show", "diff", "review", "git", "commit"],
            || Box::new(ShowChanges),
        ),
        command(
            "Preview",
            IconName::Smartphone,
            &["show", "device", "web", "simulator", "emulator"],
            || Box::new(ShowPreview),
        ),
        command(
            "Device board",
            IconName::Columns3,
            &["run", "several", "scenario", "devices", "test"],
            || Box::new(ShowBoard),
        ),
        command(
            "Team",
            IconName::Users,
            &["show", "agents", "subagents", "who", "replay"],
            || Box::new(ShowTeam),
        ),
        command(
            "Terminal",
            IconName::Terminal,
            &["show", "hide", "shell", "toggle"],
            || Box::new(ToggleTerminal),
        ),
        command(
            "Side panel",
            IconName::PanelRightOpen,
            &["show", "hide", "toggle", "collapse"],
            || Box::new(TogglePanel),
        ),
        command(
            "Sidebar",
            IconName::PanelLeftOpen,
            &["show", "hide", "toggle", "collapse", "navigation"],
            || Box::new(ToggleSidebar),
        ),
        command(
            "Commits",
            IconName::GitCommitVertical,
            &[
                "show", "hide", "toggle", "history", "tree", "log", "branches", "git",
            ],
            || Box::new(ToggleCommits),
        ),
        command("Home", IconName::House, &["overview", "inbox"], || {
            Box::new(GoHome)
        }),
        command(
            "Add project",
            IconName::FolderPlus,
            &["folder", "repository", "open"],
            || Box::new(AddProject),
        ),
        command(
            "Settings",
            IconName::Settings,
            &["preferences", "options", "shortcuts"],
            || Box::new(OpenSettings),
        ),
        command(
            "Report a problem",
            IconName::Bug,
            &["about", "version", "details", "copy", "issue", "github"],
            || Box::new(ShowAbout),
        ),
        command("Quit Usta", IconName::X, &["exit", "close"], || {
            Box::new(Quit)
        }),
    ]
    .into_iter()
    .chain(ide::commands())
    .collect()
}

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-n", NewSession, None),
        KeyBinding::new("ctrl-`", ToggleTerminal, None),
        KeyBinding::new("cmd-k", OpenPalette, None),
        KeyBinding::new("cmd-,", OpenSettings, None),
        KeyBinding::new("cmd-shift-h", GoHome, None),
        KeyBinding::new("cmd-o", AddProject, None),
        KeyBinding::new("cmd-j", TogglePanel, None),
        KeyBinding::new("cmd-b", ToggleSidebar, None),
        KeyBinding::new("cmd-shift-g", ShowChanges, None),
        KeyBinding::new("cmd-shift-v", ShowPreview, None),
        KeyBinding::new("cmd-shift-d", ShowBoard, None),
        KeyBinding::new("cmd-shift-t", ShowTeam, None),
        KeyBinding::new("ctrl-tab", NextSession, None),
        KeyBinding::new("ctrl-shift-tab", PreviousSession, None),
        KeyBinding::new("cmd-shift-a", NextNeedsYou, None),
        KeyBinding::new("cmd-l", FocusComposer, None),
        KeyBinding::new("cmd-shift-m", CycleMode, None),
        KeyBinding::new("cmd-shift-i", CycleModel, None),
        KeyBinding::new("cmd-shift-e", OpenEffort, None),
        KeyBinding::new("cmd-shift-.", StopAgent, None),
    ]);
    cx.bind_keys(ide::bindings());
    cx.bind_keys(menu::bindings());
}

fn anywhere<A: Action>(
    shell: &Entity<Shell>,
    handle: AnyWindowHandle,
    cx: &mut App,
    run: impl Fn(&Entity<Shell>, &mut Window, &mut App) + 'static,
) {
    let shell = shell.clone();
    let run = Rc::new(run);
    cx.on_action(move |_: &A, cx| {
        let (shell, run) = (shell.clone(), run.clone());
        cx.defer(move |cx| {
            handle
                .update(cx, |_, window, cx| run(&shell, window, cx))
                .ok();
        });
    });
}

fn on<A: Action>(
    shell: &Entity<Shell>,
    handle: AnyWindowHandle,
    cx: &mut App,
    run: impl Fn(&Entity<Shell>, &mut Window, &mut App) + 'static,
) {
    anywhere::<A>(shell, handle, cx, move |shell, window, cx| {
        if !window.has_active_dialog(cx) {
            run(shell, window, cx);
        }
    });
}

fn in_cockpit<A: Action>(
    shell: &Entity<Shell>,
    handle: AnyWindowHandle,
    cx: &mut App,
    run: impl Fn(&mut Cockpit, &mut Window, &mut Context<Cockpit>) + 'static,
) {
    on::<A>(shell, handle, cx, move |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        cockpit.update(cx, |cockpit, cx| run(cockpit, window, cx));
    });
}

fn toggle_beside_the_chat(
    shell: &Entity<Shell>,
    window: &mut Window,
    cx: &mut App,
    toggle: impl FnOnce(&mut Cockpit, &mut Window, &mut Context<Cockpit>),
) {
    let cockpit = shell.read(cx).cockpit().clone();
    let typed_in_a_terminal = cockpit.read(cx).types_in_a_terminal(window, cx);
    cockpit.update(cx, |cockpit, cx| toggle(cockpit, window, cx));
    if typed_in_a_terminal && !cockpit.read(cx).panel_shown() {
        let session = shell.read(cx).session().clone();
        session.update(cx, |session, cx| session.focus_composer(window, cx));
    }
}

pub fn bind(shell: &Entity<Shell>, window: &mut Window, cx: &mut App) {
    let handle = window.window_handle();
    ide::bind(shell, handle, cx);
    menu::bind(shell, handle, cx);
    let cockpit = shell.read(cx).cockpit().clone();
    let closing = cockpit.clone();
    window.on_window_should_close(cx, move |window, cx| quit::request(&closing, window, cx));
    quit::heed(&cockpit, handle, cx);
    cx.on_action(move |_: &Quit, cx| {
        let cockpit = cockpit.clone();
        cx.defer(move |cx| {
            let asked = handle.update(cx, |_, window, cx| {
                quit::request(&cockpit, window, cx);
            });
            if asked.is_err() {
                cx.quit();
            }
        });
    });
    on::<NewSession>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        new_session::open(&cockpit, None, window, cx);
    });
    on::<OpenPalette>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        command_palette::open(&cockpit, window, cx);
    });
    on::<AddProject>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        projects::pick_to_begin(&cockpit, window, cx);
    });
    on::<ShowAbout>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        about::open(&cockpit, window, cx);
    });
    on::<FocusComposer>(shell, handle, cx, |shell, window, cx| {
        let session = shell.read(cx).session().clone();
        session.update(cx, |session, cx| session.focus_composer(window, cx));
    });
    on::<CycleMode>(shell, handle, cx, |shell, _, cx| {
        let session = shell.read(cx).session().clone();
        session.update(cx, |session, cx| session.cycle_mode(cx));
    });
    on::<CycleModel>(shell, handle, cx, |shell, _, cx| {
        let session = shell.read(cx).session().clone();
        session.update(cx, |session, cx| session.cycle_model(cx));
    });
    on::<OpenEffort>(shell, handle, cx, |shell, window, cx| {
        let session = shell.read(cx).session().clone();
        session.update(cx, |session, cx| session.open_effort(window, cx));
    });
    on::<StopAgent>(shell, handle, cx, |shell, _, cx| {
        let session = shell.read(cx).session().clone();
        session.update(cx, |session, cx| session.stop_agent(cx));
    });
    on::<ToggleTerminal>(shell, handle, cx, |shell, window, cx| {
        toggle_beside_the_chat(shell, window, cx, Cockpit::toggle_terminal);
    });
    in_cockpit::<OpenSettings>(shell, handle, cx, |cockpit, _, cx| {
        cockpit.show_settings(cx);
    });
    in_cockpit::<GoHome>(shell, handle, cx, |cockpit, _, cx| cockpit.show_home(cx));
    on::<TogglePanel>(shell, handle, cx, |shell, window, cx| {
        toggle_beside_the_chat(shell, window, cx, |cockpit, _, cx| cockpit.toggle_panel(cx));
    });
    in_cockpit::<ToggleSidebar>(shell, handle, cx, |cockpit, _, cx| {
        cockpit.toggle_sidebar(cx);
    });
    on::<ToggleCommits>(shell, handle, cx, |shell, window, cx| {
        let (cockpit, sidebar) = {
            let shell = shell.read(cx);
            (shell.cockpit().clone(), shell.sidebar().clone())
        };
        let hides = cockpit.read(cx).sidebar_shown() && sidebar.read(cx).commits_shown(cx);
        cockpit.update(cx, |cockpit, cx| cockpit.show_sidebar(cx));
        sidebar.update(cx, |sidebar, cx| match hides {
            true => sidebar.show_commits(false, cx),
            false => sidebar.focus_commits(window, cx),
        });
    });
    on::<ShowChanges>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
        if cockpit.read(cx).can_commit() {
            let panel = shell.read(cx).panel().clone();
            panel.update(cx, |panel, cx| panel.write_the_commit(window, cx));
        }
    });
    in_cockpit::<ShowPreview>(shell, handle, cx, |cockpit, _, cx| {
        cockpit.show_panel(PanelTab::Preview, cx);
    });
    in_cockpit::<ShowBoard>(shell, handle, cx, |cockpit, _, cx| cockpit.open_board(cx));
    on::<ShowTeam>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        if !cockpit.update(cx, |cockpit, cx| cockpit.show_team(cx)) {
            toasts::push(Toast::info(NO_TEAM).key(NO_TEAM), window, cx);
            return;
        }
        let team = shell.read(cx).panel().read(cx).team().clone();
        team.update(cx, |team, cx| team.take_the_keyboard(window, cx));
    });
    in_cockpit::<NextSession>(shell, handle, cx, |cockpit, _, cx| {
        cockpit.step_session(1, cx);
    });
    in_cockpit::<PreviousSession>(shell, handle, cx, |cockpit, _, cx| {
        cockpit.step_session(-1, cx);
    });
    on::<NextNeedsYou>(shell, handle, cx, |shell, window, cx| {
        let (cockpit, session) = (
            shell.read(cx).cockpit().clone(),
            shell.read(cx).session().clone(),
        );
        cockpit.update(cx, |cockpit, cx| cockpit.open_next_pending(cx));
        session.update(cx, |session, cx| session.reach_request(window, cx));
    });
}
