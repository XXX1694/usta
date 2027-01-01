use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_bridge::Health;
use ade_core::{AgentKind, BusEvent, Project, ProjectId, SessionId};
use ade_project::settings_file;
use ade_ui::cockpit::Choices;
use ade_ui::{Shell, ids};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use crate::farewell::settings_shown;
use crate::script::script;
use crate::support::settings::click;
use crate::support::stand::{Stand, stand};
use crate::support::{agent_screen, feed, frame, use_plain_shell, wait_until};

const LOOKS_FIRST: &str = concat!(
    "cat .claude/settings.local.json > \"$0.found\" 2> /dev/null\n",
    "printf '%s\\n' \"$*\" > \"$0.args\"\n",
    "printf 'ready\\n'\n",
    "exec cat",
);

pub struct Agent(PathBuf);

impl Agent {
    fn note(&self, kind: &str) -> String {
        let name = format!("{}{kind}", self.0.display());
        fs::read_to_string(name).unwrap_or_default()
    }

    pub fn found(&self) -> Value {
        serde_json::from_str(&self.note(".found")).unwrap_or_default()
    }

    pub fn given(&self) -> Value {
        let line = self.note(".args");
        let (_, given) = line
            .split_once(" --settings '")
            .expect("settings are given");
        let given = given.trim_end().strip_suffix('\'').unwrap();
        serde_json::from_str(&given.replace("'\\''", "'")).unwrap()
    }
}

pub fn agent(stand: &Stand, shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Agent {
    use_plain_shell(shell, cx);
    let place = stand.base.join("agent");
    script(&place, LOOKS_FIRST);
    let program = place.to_string_lossy().into_owned();
    stand.cockpit.update(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().clone();
        terminals.update(cx, |terminals, _| terminals.set_shell(program));
    });
    Agent(place)
}

pub fn begins(
    stand: &Stand,
    project: ProjectId,
    kind: AgentKind,
    cx: &mut VisualTestContext,
) -> SessionId {
    cx.update(|window, cx| {
        stand.cockpit.update(cx, |cockpit, cx| {
            let choices = Choices::default().of(kind);
            cockpit.start_session(project, choices, window, cx).unwrap()
        })
    })
}

pub fn is_ready(shell: &Entity<Shell>, id: SessionId, cx: &mut VisualTestContext) {
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(shell, id, cx).contains("ready")
    });
}

pub fn commands(settings: &Value, event: &str) -> Vec<String> {
    let groups = settings["hooks"][event].as_array().into_iter().flatten();
    let handlers = groups.flat_map(|group| group["hooks"].as_array().into_iter().flatten());
    let commands = handlers.filter_map(|handler| handler["command"].as_str());
    commands.map(str::to_owned).collect()
}

fn write(root: &Path, settings: &Value) {
    let file = settings_file(root);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, settings.to_string()).unwrap();
}

#[gpui_kit::test]
fn an_agent_begun_after_the_file_was_wiped_is_guarded(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    let agent = agent(&stand, &shell, cx);
    let root = stand.folder("shop");
    let shop = stand.add(&root, cx);
    assert_eq!(stand.health(shop, cx), Some(Health::Installed));
    fs::remove_dir_all(root.join(".claude")).unwrap();

    let id = begins(&stand, shop, AgentKind::Claude, cx);
    is_ready(&shell, id, cx);

    let (found, given) = (agent.found(), agent.given());
    assert_eq!(commands(&given, "PreToolUse").len(), 4, "{given}");
    assert_eq!(given["disableAllHooks"], false);
    assert_eq!(
        found["hooks"], given["hooks"],
        "word for word, or each of them speaks twice"
    );
}

#[gpui_kit::test]
fn lines_of_an_older_usta_are_renewed_before_the_agent_reads_them(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    let agent = agent(&stand, &shell, cx);
    let root = stand.folder("shop");
    let shop = stand.add(&root, cx);
    let older = "'/data/bin/usta-hook' guard PreToolUse";
    write(
        &root,
        &json!({ "hooks": {
            "PreToolUse": [{ "matcher": "Bash", "hooks": [{ "type": "command", "command": older }] }],
            "Stop": [{ "hooks": [{ "type": "command", "command": "say done" }] }],
        } }),
    );

    let id = begins(&stand, shop, AgentKind::Claude, cx);
    is_ready(&shell, id, cx);

    let (found, given) = (agent.found(), agent.given());
    assert!(!commands(&found, "PreToolUse").contains(&older.to_owned()));
    assert_eq!(found["hooks"]["PreToolUse"], given["hooks"]["PreToolUse"]);
    assert_eq!(commands(&found, "Stop")[0], "say done", "theirs stays");
    assert!(!commands(&given, "Stop").contains(&"say done".to_owned()));
}

#[gpui_kit::test]
fn an_agent_beside_a_line_of_the_team_has_the_guard_and_not_our_line(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    let agent = agent(&stand, &shell, cx);
    let root = stand.folder("shop");
    fs::create_dir_all(root.join(".claude")).unwrap();
    fs::write(
        root.join(".claude/settings.json"),
        r#"{"statusLine":{"type":"command","command":"the-line-of-the-team"}}"#,
    )
    .unwrap();
    let shop = stand.add(&root, cx);

    let id = begins(&stand, shop, AgentKind::Claude, cx);
    is_ready(&shell, id, cx);

    let given = agent.given();
    assert!(given.get("statusLine").is_none(), "{given}");
    assert_eq!(commands(&given, "PreToolUse").len(), 4);
    assert_eq!(given["disableAllHooks"], false);
}

#[gpui_kit::test]
fn a_wiped_file_comes_back_when_usta_looks_at_the_folder(cx: &mut TestAppContext) {
    let (stand, _shell, cx) = stand(cx);
    let (root, gone) = (stand.folder("shop"), stand.folder("blog"));
    let (shop, blog) = (stand.add(&root, cx), stand.add(&gone, cx));
    fs::remove_dir_all(root.join(".claude")).unwrap();
    fs::remove_dir_all(&gone).unwrap();

    let looks = |cx: &mut VisualTestContext| {
        stand
            .cockpit
            .update(cx, |cockpit, cx| cockpit.look_at_the_ground(cx));
        frame(cx);
    };
    looks(cx);
    wait_until(cx, "the file to come back", |_| {
        settings_file(&root).exists()
    });
    assert_eq!(stand.health(shop, cx), Some(Health::Installed));
    assert!(!gone.exists(), "a folder that is gone is not made again");
    assert!(stand.said(blog, cx).is_some());

    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.leave_the_projects(cx));
    frame(cx);
    looks(cx);
    assert!(!settings_file(&root).exists(), "the person took it out");
}

#[gpui_kit::test]
fn an_agent_does_not_make_a_folder_that_is_gone(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    agent(&stand, &shell, cx);
    let root = stand.folder("shop");
    let shop = stand.add(&root, cx);
    fs::remove_dir_all(&root).unwrap();

    let id = begins(&stand, shop, AgentKind::Claude, cx);
    wait_until(cx, "the agent to fail", |cx| {
        stand.cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.state().session(id).unwrap();
            known.trouble.is_some()
        })
    });

    assert!(!root.exists());
}

#[gpui_kit::test]
fn a_terminal_where_somebody_types_claude_has_the_file(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    agent(&stand, &shell, cx);
    let root = stand.folder("shop");
    let known = Project::new("shop", &root);
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(known.clone()))]);
    assert_eq!(stand.health(known.id, cx), Some(Health::Missing));

    let id = begins(&stand, known.id, AgentKind::Shell, cx);
    is_ready(&shell, id, cx);

    wait_until(cx, "the hooks to be installed", |cx| {
        stand.health(known.id, cx) == Some(Health::Installed)
    });
    assert!(settings_file(&root).exists());
}

#[gpui_kit::test]
fn a_press_that_finds_nothing_to_take_out_is_no_leave(cx: &mut TestAppContext) {
    let (stand, shell, cx) = stand(cx);
    agent(&stand, &shell, cx);
    let root = stand.folder("shop");
    let shop = stand.add(&root, cx);
    settings_shown(&stand, cx);
    fs::remove_dir_all(root.join(".claude")).unwrap();

    click(ids::SETTINGS_LEAVE, cx);
    wait_until(cx, "the look at what is left", |cx| {
        stand.health(shop, cx) == Some(Health::Missing)
    });

    let id = begins(&stand, shop, AgentKind::Shell, cx);
    is_ready(&shell, id, cx);
    wait_until(cx, "the hooks to come back", |cx| {
        stand.health(shop, cx) == Some(Health::Installed)
    });
    assert!(settings_file(&root).exists(), "nobody asked Usta to leave");
}
