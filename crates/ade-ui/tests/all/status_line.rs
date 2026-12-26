use std::fs;
use std::path::{Path, PathBuf};

use ade_core::{Project, ProjectId};
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support;
use crate::support::failing::{Desk, Stage};
use crate::support::repo::Repo;
use crate::support::wait_until;

const AS_DOCUMENTED: &str = r#"
given=""; before=""
for word in "$@"; do
    [ "$before" = --settings ] && given="$word"
    before="$word"
done
line() { plutil -extract statusLine.command raw -o - - 2>/dev/null; }
command="$(printf '%s' "$given" | line)" \
    || command="$(line < "MAIN/.claude/settings.local.json")" \
    || command="$(line < .claude/settings.local.json)"
start
printf '{"session_id":"x","rate_limits":{"five_hour":{"used_percentage":41}}}' \
    | /bin/sh -c "$command" > "$stage/line"
echo told
rest
"#;

fn worktree(repo: &Repo, line: &str) -> PathBuf {
    let settings = repo.root.join(".claude/settings.local.json");
    fs::create_dir_all(settings.parent().unwrap()).unwrap();
    let told = serde_json::json!({ "statusLine": { "type": "command", "command": line } });
    fs::write(settings, told.to_string()).unwrap();
    let folder = repo.base.join("aside");
    repo.git(&["worktree", "add", "-q", folder.to_str().unwrap()]);
    folder
}

fn known(desk: &Desk, folder: &Path, cx: &mut VisualTestContext) -> ProjectId {
    let project = desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.register_project(Project::new("harbor_app", folder), cx)
    });
    wait_until(cx, "the hooks", |cx| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.hook_health(project).is_some())
    });
    project
}

fn told(line: &str, cx: &mut TestAppContext) -> (Option<u8>, bool, Vec<String>) {
    let repo = Repo::new();
    let folder = worktree(&repo, line);
    let main = repo.root.to_string_lossy().into_owned();
    let stage = Stage::new(&AS_DOCUMENTED.replace("MAIN", &main));
    let (desk, cx) = stage.opens(cx);
    let installer = stage.installer();
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.use_hooks(installer, cx));
    let project = known(&desk, &folder, cx);
    let id = desk.begins(&folder, cx);
    wait_until(cx, "the line to be asked for", |cx| {
        support::agent_screen(&desk.shell, id, cx).contains("told")
    });
    support::later(cx);
    let plan = desk.session(id, cx).plan;
    let own = desk
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.keeps_its_own_status_line(project));
    (
        plan.and_then(|plan| plan.five_hour_percent),
        own,
        stage.runs(),
    )
}

#[gpui_kit::test]
fn the_line_of_another_usta_in_the_main_checkout_does_not_swallow_ours(cx: &mut TestAppContext) {
    let (limit, own, _) = told("[ -x '/elsewhere/usta-hook' ] || true", cx);
    assert_eq!(limit, Some(41));
    assert!(!own);
}

#[gpui_kit::test]
fn a_line_the_person_has_in_the_main_checkout_stays_and_is_told(cx: &mut TestAppContext) {
    let (limit, own, runs) = told("cat > /dev/null; echo mine", cx);
    assert_eq!(limit, None);
    assert!(own, "the page says why there are no limits");
    assert!(!runs[0].contains("statusLine"), "{runs:?}");
    for guard in ["\"disableAllHooks\":false", "guard PreToolUse"] {
        assert!(runs[0].contains(guard), "the guard stands: {runs:?}");
    }
}
