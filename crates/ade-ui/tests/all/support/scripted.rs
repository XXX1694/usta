use std::path::{Path, PathBuf};
use std::process::Command;

use ade_bridge::Forwarder;
use serde_json::{Value, json};

use crate::script::script;

pub const AGENT_SESSION: &str = "5f0c2d0e-8a57-4f0e-9a43-6d1b2f1f7c11";
const TOOL_USE: &str = "toolu_01UstaScriptedEdit";

pub struct Task<'a> {
    pub root: &'a Path,
    pub file: &'a str,
    pub before: &'a str,
    pub after: &'a str,
    pub first_line: (&'a str, &'a str),
    pub prompt: &'a str,
    pub answer: &'a str,
}

pub struct ScriptedAgent {
    stage: PathBuf,
    pub program: String,
}

impl ScriptedAgent {
    pub fn heard(&self) -> String {
        std::fs::read_to_string(self.stage.join("prompt")).unwrap_or_default()
    }

    pub fn was_told(&self) -> String {
        std::fs::read_to_string(self.stage.join("answer")).unwrap_or_default()
    }
}

fn quoted(path: &Path) -> String {
    let text = path.to_string_lossy();
    assert!(!text.contains('\''), "{text} cannot be quoted for sh");
    format!("'{text}'")
}

fn told(stage: &Path, name: &str, common: &Value, event: &str, more: Value) {
    let mut body = common.clone();
    let fields = body.as_object_mut().unwrap();
    fields.insert("hook_event_name".to_owned(), json!(event));
    for (key, value) in more.as_object().unwrap() {
        fields.insert(key.clone(), value.clone());
    }
    std::fs::write(stage.join(name), serde_json::to_vec(&body).unwrap()).unwrap();
}

pub fn macos_has_looked_at(program: &Path) {
    let mut first = Command::new(program);
    let ended = first.env_remove("USTA_SESSION").status();
    assert!(ended.unwrap().success());
}

pub fn scripted_agent(home: &Path, stage: &Path, task: &Task<'_>) -> ScriptedAgent {
    let target = task.root.join(task.file);
    let common = json!({
        "session_id": AGENT_SESSION,
        "transcript_path": stage.join("transcript.jsonl"),
        "cwd": task.root,
        "permission_mode": "default",
    });
    let input = json!({
        "file_path": target,
        "old_string": task.first_line.0,
        "new_string": task.first_line.1,
        "replace_all": false,
    });
    told(
        stage,
        "start.json",
        &common,
        "SessionStart",
        json!({ "source": "startup", "model": "claude-opus-5-5" }),
    );
    told(
        stage,
        "prompt.json",
        &common,
        "UserPromptSubmit",
        json!({ "prompt": task.prompt }),
    );
    told(
        stage,
        "before.json",
        &common,
        "PreToolUse",
        json!({ "tool_name": "Edit", "tool_input": input, "tool_use_id": TOOL_USE }),
    );
    told(
        stage,
        "ask.json",
        &common,
        "PermissionRequest",
        json!({
            "tool_name": "Edit",
            "tool_input": input,
            "permission_suggestions": [
                { "type": "setMode", "mode": "acceptEdits", "destination": "session" }
            ],
        }),
    );
    told(
        stage,
        "after.json",
        &common,
        "PostToolUse",
        json!({
            "tool_name": "Edit",
            "tool_input": input,
            "tool_use_id": TOOL_USE,
            "duration_ms": 12,
            "tool_response": {
                "filePath": target,
                "oldString": task.first_line.0,
                "newString": task.first_line.1,
                "originalFile": task.before,
                "structuredPatch": [{
                    "oldStart": 1,
                    "oldLines": 2,
                    "newStart": 1,
                    "newLines": 2,
                    "lines": [
                        format!("-{}", task.first_line.0),
                        format!("+{}", task.first_line.1),
                        " line 2",
                    ],
                }],
                "userModified": false,
                "replaceAll": false,
            },
        }),
    );
    told(
        stage,
        "stop.json",
        &common,
        "Stop",
        json!({ "stop_hook_active": false, "last_assistant_message": task.answer }),
    );
    std::fs::write(stage.join("edited"), task.after).unwrap();

    let program = stage.join("scripted-agent");
    let does = format!(
        concat!(
            "stage={stage}\n",
            "hook={hook}\n",
            "\"$hook\" notify SessionStart < \"$stage/start.json\"\n",
            "printf 'ready\\n'\n",
            "IFS= read -r prompt\n",
            "printf '%s' \"$prompt\" > \"$stage/prompt\"\n",
            "\"$hook\" notify UserPromptSubmit < \"$stage/prompt.json\"\n",
            "\"$hook\" notify PreToolUse < \"$stage/before.json\"\n",
            "answer=\"$(\"$hook\" ask PermissionRequest < \"$stage/ask.json\")\"\n",
            "printf '%s' \"$answer\" > \"$stage/answer\"\n",
            "case \"$answer\" in\n",
            "*'\"allow\"'*)\n",
            "    cp \"$stage/edited\" {target}\n",
            "    \"$hook\" notify PostToolUse < \"$stage/after.json\"\n",
            "    ;;\n",
            "esac\n",
            "\"$hook\" notify Stop < \"$stage/stop.json\"\n",
            "printf 'finished\\n'\n",
            "exec cat",
        ),
        stage = quoted(stage),
        hook = quoted(&Forwarder::at(home).script),
        target = quoted(&target),
    );
    script(&program, &does);
    ScriptedAgent {
        stage: stage.to_owned(),
        program: program.to_string_lossy().into_owned(),
    }
}
