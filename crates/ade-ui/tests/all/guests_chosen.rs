use ade_core::{AgentKind, Guest, Project};
use ade_ui::cockpit::Availability;
use ade_ui::new_session::NewSessionForm;
use ade_ui::{ids, prefs};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext as _, Entity, TestAppContext, VisualTestContext, px, size};

use crate::script::known_to_macos;
use crate::support::mac::{Mac, SIGNED_IN, until};
use crate::support::pointer::bounds;
use crate::support::{cockpit, frame, open};

const VERSION: &str = "2.1.357 (Claude Code)";

fn gemini() -> Guest {
    Guest::named("gemini", "Gemini CLI").always_asking(true)
}

fn opened<'a>(
    mac: &Mac,
    folder: &std::path::Path,
    cx: &'a mut TestAppContext,
) -> (Entity<NewSessionForm>, &'a mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(1600.)));
    let desk = mac.move_in(&shell, cx);
    desk.update(cx, |cockpit, cx| cockpit.check_readiness(cx));
    until(cx, "the first look", |cx| {
        desk.read_with(cx, |cockpit, _| !cockpit.is_checking_readiness())
    });
    let project = desk.update(cx, |cockpit, cx| {
        cockpit.register_project(Project::new("harbor_app", folder), cx)
    });
    let cockpit = cockpit(&shell, cx);
    let form = cx.update(|window, cx| {
        let form = cx.new(|cx| NewSessionForm::new(cockpit, Some(project), window, cx));
        ade_ui::new_session::show(form.clone(), window, cx);
        form
    });
    frame(cx);
    cx.update(|window, cx| window.click(ids::NEW_SESSION_CHOICES, cx));
    frame(cx);
    (form, cx)
}

fn label(cx: &mut VisualTestContext, id: &'static str) -> String {
    cx.update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

#[gpui_kit::test]
fn an_agent_that_is_not_here_is_told_with_its_command_and_looked_for_again(
    cx: &mut TestAppContext,
) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    mac.account("bin", SIGNED_IN);
    let folder = tempfile::tempdir().unwrap();
    let (form, cx) = opened(&mac, folder.path(), cx);
    assert_eq!(label(cx, ids::NEW_SESSION_AGENTS), "Claude Code");
    cx.update(|window, cx| {
        form.update(cx, |form, cx| form.take_guest(gemini(), window, cx));
    });
    frame(cx);
    assert_eq!(label(cx, ids::NEW_SESSION_AGENTS), "Gemini CLI");
    assert_eq!(
        label(cx, ids::NEW_SESSION_REMARK),
        "Not tried yet with a real Gemini CLI: tell us"
    );
    for of_claude in [
        ids::NEW_SESSION_MODE,
        ids::NEW_SESSION_MODEL,
        ids::NEW_SESSION_EFFORT,
    ] {
        assert!(bounds(cx, of_claude).is_none(), "{of_claude}");
    }
    assert!(bounds(cx, ids::NEW_SESSION_IN_THE_WAY).is_some());
    assert!(bounds(cx, ids::NEW_SESSION_TASK).is_some());
    let start = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.find(ids::NEW_SESSION_START).disabled() != Some(true))
    };
    assert!(!start(cx));
    mac.link("bin/gemini", &known_to_macos("gemini", "#!/bin/sh\n"));
    let looks = || mac.asked().matches("command -v 'gemini'").count();
    let looked = looks();
    assert!(looked > 0, "{}", mac.asked());
    cx.update(|window, cx| window.click(ids::NEW_SESSION_LOOK_AGAIN, cx));
    until(cx, "the button to ask for the agent again", |_| {
        looks() > looked
    });
    let desk = form.read_with(cx, |form, _| form.cockpit().clone());
    until(cx, "the cockpit to know the agent", |cx| {
        let known = desk.read_with(cx, |cockpit, _| cockpit.availability_of(&gemini()));
        known == Availability::Found
    });
    until(cx, "the row to go", |cx| {
        bounds(cx, ids::NEW_SESSION_IN_THE_WAY).is_none()
    });
    assert!(start(cx));
}

#[gpui_kit::test]
fn an_agent_of_ones_own_is_added_once_and_kept(cx: &mut TestAppContext) {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    mac.account("bin", SIGNED_IN);
    let folder = tempfile::tempdir().unwrap();
    let (form, cx) = opened(&mac, folder.path(), cx);
    for (name, line, is_added) in [
        ("", "opencode acp", false),
        ("OpenCode", "", false),
        ("OpenCode", "opencode acp", true),
        ("OpenCode", "opencode acp --quiet", true),
    ] {
        let added = cx.update(|window, cx| {
            form.update(cx, |form, cx| {
                form.write_another((name, line), window, cx);
                form.add_another(window, cx)
            })
        });
        assert_eq!(added, is_added, "{name} {line}");
    }
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.write_another(("Open Code", "opencode acp --quiet"), window, cx);
        });
        window.press("enter", cx);
    });
    frame(cx);
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
    let chosen = form.read_with(cx, |form, _| form.choices());
    let guest = chosen.guest.unwrap();
    assert_eq!(chosen.agent, AgentKind::Acp);
    assert_eq!(guest.line.as_deref(), Some("opencode acp --quiet"));
    assert!(!guest.always_asks);
    let kept = cx.update(|_, cx| prefs::current(cx).own_agents);
    assert_eq!(kept, [guest]);
    frame(cx);
    assert_eq!(
        label(cx, ids::NEW_SESSION_OWN_REMOVE),
        "Remove from the list"
    );
    cx.update(|window, cx| window.click(ids::NEW_SESSION_OWN_REMOVE, cx));
    frame(cx);
    assert!(cx.update(|_, cx| prefs::current(cx).own_agents).is_empty());
    assert_eq!(label(cx, ids::NEW_SESSION_AGENTS), "Claude Code");
}
