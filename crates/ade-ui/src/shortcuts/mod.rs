use std::rc::Rc;

use ade_words as say;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{Action, AnyWindowHandle, App, Context, Entity, KeyBinding, Window, actions};

use crate::closed::{self, Part};
use crate::cockpit::{Cockpit, PanelTab};
use crate::shell::Shell;
use crate::tips::{self, Tip};
use crate::toasts::{self, Toast};
use crate::{about, command_palette, home, new_session, new_task, projects, quit, release, sounds};

const SOUNDS: &str = "sounds";

mod areas;
mod bar;
mod beside;
mod code;
mod command;
mod find;
mod ide;
mod lines;
mod menu;
mod own;
mod refused;
mod requests;
mod step;
mod talk;
mod text;

pub use areas::*;
pub use bar::{ShowBar, ToggleBar};
pub use beside::{CloseColumn, OpenBeside, PanelApart, ToTheLeft, ToTheRight};
pub use code::*;
pub use command::{Command, commands, commands_for, every_command, the_palette, titled};
pub use find::*;
pub use ide::*;
pub use lines::*;
pub use menu::*;
pub use own::Layout;
pub use refused::{Refusal, shown};
pub use requests::{NextRequest, PreviousRequest};
pub use step::*;
pub use talk::{AskOnTheSide, ContinueApart, Dictate};
pub use text::{LargerText, SmallerText, UsualText};

actions!(
    usta,
    [
        Quit,
        ToggleTerminal,
        NewSession,
        NewTask,
        OpenPalette,
        OpenSettings,
        LookForUpdate,
        ToggleSounds,
        GoHome,
        AddProject,
        TogglePanel,
        ToggleSidebar,
        ToggleCommits,
        ShowChanges,
        ShowPreview,
        ShowBoard,
        PointAtElement,
        ShowAbout,
        ShowVersions,
        ShowTeam,
        NextSession,
        PreviousSession,
        NextNeedsYou,
        FocusComposer,
        CycleMode,
        CycleModel,
        OpenEffort,
        StopAgent,
        SendToPhone,
        DisconnectPhone,
        SaveDecision,
        CompareVariants,
        CopyMorning,
        CopyNightPicture
    ]
);

fn usual_bindings() -> Vec<KeyBinding> {
    let own = [
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-n", NewSession, None),
        KeyBinding::new("cmd-shift-n", NewTask, None),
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
        KeyBinding::new("cmd-shift-s", PointAtElement, None),
        KeyBinding::new("cmd-shift-t", ShowTeam, None),
        KeyBinding::new("ctrl-tab", NextSession, None),
        KeyBinding::new("ctrl-shift-tab", PreviousSession, None),
        KeyBinding::new("cmd-shift-a", NextNeedsYou, None),
        KeyBinding::new("cmd-l", FocusComposer, None),
        KeyBinding::new("cmd-shift-m", CycleMode, None),
        KeyBinding::new("cmd-shift-i", CycleModel, None),
        KeyBinding::new("cmd-shift-e", OpenEffort, None),
        KeyBinding::new("cmd-shift-.", StopAgent, None),
    ];
    own.into_iter()
        .chain(bar::bindings())
        .chain(beside::bindings())
        .chain(ide::bindings())
        .chain(menu::bindings())
        .chain(talk::bindings())
        .chain(find::bindings())
        .chain(requests::bindings())
        .chain(text::bindings())
        .chain(code::bindings())
        .chain(lines::bindings())
        .chain(areas::bindings())
        .collect()
}

pub fn bind_keys(cx: &mut App) {
    let of_usta = Layout::in_force(cx).bindings(cx);
    let of_others = own::of_others(&of_usta, cx);
    cx.clear_key_bindings();
    cx.bind_keys(of_others);
    cx.bind_keys(closed::open_bindings(of_usta));
}

pub fn follow(cx: &mut App) {
    bind_keys(cx);
    cx.set_menus(menus());
}

fn anywhere<A: Action>(
    shell: &Entity<Shell>,
    handle: AnyWindowHandle,
    cx: &mut App,
    run: impl Fn(&Entity<Shell>, &mut Window, &mut App) + 'static,
) {
    let shell = shell.clone();
    let run = Rc::new(run);
    cx.on_action(move |action: &A, cx| {
        if closed::hides(action) {
            return;
        }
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
    bar::bind(shell, handle, cx);
    beside::bind(shell, handle, cx);
    ide::bind(shell, handle, cx);
    code::bind(shell, handle, cx);
    lines::bind(shell, handle, cx);
    areas::bind(shell, handle, cx);
    menu::bind(shell, handle, cx);
    step::bind(shell, handle, cx);
    talk::bind(shell, handle, cx);
    find::bind(shell, handle, cx);
    requests::bind(shell, handle, cx);
    let cockpit = shell.read(cx).cockpit().clone();
    cockpit.update(cx, |cockpit, _| cockpit.runs_in_the_window(window));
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
    in_cockpit::<CompareVariants>(shell, handle, cx, |cockpit, _, cx| {
        if let Some(group) = cockpit.latest_variants() {
            cockpit.open_variants(group, cx);
        }
    });
    on::<NewTask>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        new_task::open(&cockpit, window, cx);
    });
    on::<CopyMorning>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        home::summary::copy(&cockpit, window, cx);
    });
    on::<CopyNightPicture>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        home::night::picture::copy(&cockpit, window, cx);
    });
    on::<OpenPalette>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        command_palette::open(&cockpit, window, cx);
    });
    on::<AddProject>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        projects::pick_to_begin(&cockpit, window, cx);
    });
    on::<ShowVersions>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        about::show(&cockpit, window, cx);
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
    on::<SaveDecision>(shell, handle, cx, |shell, window, cx| {
        let session = shell.read(cx).session().clone();
        session.update(cx, |session, cx| session.keep_the_last_decision(window, cx));
    });
    on::<StopAgent>(shell, handle, cx, |shell, _, cx| {
        let session = shell.read(cx).session().clone();
        session.update(cx, |session, cx| session.stop_agent(cx));
    });
    on::<SendToPhone>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        cockpit.update(cx, |cockpit, cx| {
            if let Some(id) = cockpit.phone_in_reach(cx) {
                cockpit.sends_to_the_phone(id, window, cx);
            }
        });
    });
    on::<DisconnectPhone>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        cockpit.update(cx, |cockpit, cx| {
            let linked = cockpit.phone_in_reach(cx);
            if let Some(id) = linked.filter(|id| cockpit.is_on_the_phone(*id)) {
                cockpit.disconnects_the_phone(id, window, cx);
            }
        });
    });
    on::<ToggleTerminal>(shell, handle, cx, |shell, window, cx| {
        toggle_beside_the_chat(shell, window, cx, Cockpit::toggle_terminal);
    });
    in_cockpit::<OpenSettings>(shell, handle, cx, |cockpit, _, cx| {
        cockpit.show_settings(cx);
    });
    on::<ToggleSounds>(shell, handle, cx, |_, window, cx| {
        let told = sounds::turn(cx);
        toasts::push(Toast::info(told).key(SOUNDS), window, cx);
    });
    on::<LookForUpdate>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        release::look_now(&cockpit, window, cx);
    });
    in_cockpit::<GoHome>(shell, handle, cx, |cockpit, _, cx| cockpit.show_home(cx));
    on::<TogglePanel>(shell, handle, cx, |shell, window, cx| {
        toggle_beside_the_chat(shell, window, cx, |cockpit, _, cx| cockpit.toggle_panel(cx));
    });
    in_cockpit::<ToggleSidebar>(shell, handle, cx, |cockpit, _, cx| {
        cockpit.toggle_projects(cx);
    });
    on::<ToggleCommits>(shell, handle, cx, |shell, window, cx| {
        let (cockpit, trees) = {
            let shell = shell.read(cx);
            (shell.cockpit().clone(), shell.trees().clone())
        };
        let view = cockpit.read(cx);
        let hides = view.panel_tab() == PanelTab::Commits && view.panel_shown();
        match hides {
            true => cockpit.update(cx, |cockpit, cx| cockpit.toggle_panel(cx)),
            false => trees.show(PanelTab::Commits, &cockpit, window, cx),
        }
    });
    on::<ShowChanges>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
        let view = cockpit.read(cx);
        if view.can_commit() && !view.panel_is_apart() {
            let panel = shell.read(cx).panel().clone();
            panel.update(cx, |panel, cx| panel.write_the_commit(window, cx));
        }
    });
    in_cockpit::<ShowPreview>(shell, handle, cx, |cockpit, _, cx| {
        cockpit.show_panel(PanelTab::Preview, cx);
    });
    in_cockpit::<ShowBoard>(shell, handle, cx, |cockpit, _, cx| cockpit.open_board(cx));
    on::<PointAtElement>(shell, handle, cx, |shell, window, cx| {
        let panel = shell.read(cx).panel().clone();
        panel.update(cx, |panel, cx| panel.point_from_the_keyboard(window, cx));
    });
    on::<ShowTeam>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        if !cockpit.update(cx, |cockpit, cx| cockpit.show_team(cx)) {
            toasts::push(
                Toast::info(say::commands::no_team()).key("no-team"),
                window,
                cx,
            );
            return;
        }
        if cockpit.read(cx).panel_is_apart() {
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
        if Part::Triage.is_open() {
            tips::followed(Tip::NextNeedsYou, cx);
            let triage = shell.read(cx).triage().clone();
            return triage.update(cx, |triage, cx| triage.next(window, cx));
        }
        let (cockpit, session) = (
            shell.read(cx).cockpit().clone(),
            shell.read(cx).session().clone(),
        );
        cockpit.update(cx, |cockpit, cx| cockpit.open_next_pending(cx));
        session.update(cx, |session, cx| session.reach_request(window, cx));
    });
}
