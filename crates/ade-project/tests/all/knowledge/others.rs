use ade_project::knowledge::{Loads, NotLoaded, Owner, Sort, tokens};
use serde_json::json;

use super::home::{Home, named, names};

const INSTALLED: &str = ".claude/plugins/installed_plugins.json";

fn plugin(home: &Home, id: &str, scope: &str) {
    let name = id.split('@').next().unwrap();
    let folder = home.places.home.join(format!("cache/{name}"));
    let install = json!([{ "scope": scope, "installPath": folder, "version": "1.0.0" }]);
    home.write_json(
        INSTALLED,
        json!({ "version": 2, "plugins": { id: install } }),
    );
}

#[test]
fn a_plugin_brings_its_skills_agents_servers_and_hooks_under_its_name() {
    let home = Home::new();
    plugin(&home, "sketch@shop", "user");
    let skill = "---\ndescription: Draws a screen\n---\nbody\n";
    home.write("cache/sketch/skills/draw/SKILL.md", skill);
    home.write(
        "cache/sketch/agents/critic.md",
        "---\ndescription: Judges\n---\n",
    );
    home.write_json(
        "cache/sketch/.mcp.json",
        json!({ "board": { "url": "https://b.test" } }),
    );
    let hook = json!([{ "hooks": [{ "type": "command", "command": "look.sh" }] }]);
    home.write_json(
        "cache/sketch/hooks/hooks.json",
        json!({ "hooks": { "Stop": hook } }),
    );
    let known = home.knows();
    let owner = Owner::Plugin("sketch".to_owned());
    for (name, loads) in [
        ("sketch:draw", Loads::AtStart),
        ("sketch:critic", Loads::AtStart),
        ("board", Loads::AtStart),
        ("Stop", Loads::Runs),
    ] {
        let source = named(&known, name);
        assert_eq!((&source.owner, &source.loads), (&owner, &loads), "{name}");
    }
    assert_eq!(named(&known, "board").tokens, None);
    assert_eq!(named(&known, "board").about, "http");
    assert!(known.shares(None).plugins > 0);

    home.write_json(
        "harbor/.claude/settings.json",
        json!({ "enabledPlugins": { "sketch@shop": false } }),
    );
    assert!(names(&home.knows(), Sort::Skill).is_empty());
}

#[test]
fn a_plugin_of_another_project_and_an_unknown_list_are_not_taken_for_ours() {
    let home = Home::new();
    plugin(&home, "sketch@shop", "project");
    home.write(
        "cache/sketch/skills/draw/SKILL.md",
        "---\ndescription: x\n---\n",
    );
    let known = home.knows();
    assert!(names(&known, Sort::Skill).is_empty());
    assert!(!known.are_plugins_unread);

    home.write(INSTALLED, "[1, 2");
    home.write("harbor/CLAUDE.md", "rule\n");
    let known = home.knows();
    assert!(known.are_plugins_unread);
    assert_eq!(names(&known, Sort::Rules), ["CLAUDE.md"]);
}

#[test]
fn a_plugin_beside_the_skills_is_read_and_one_of_the_project_only_when_trusted() {
    let home = Home::new();
    let write = |place: &str, name: &str| {
        let folder = format!("{place}/skills/{name}");
        home.write_json(
            format!("{folder}/.claude-plugin/plugin.json"),
            json!({ "name": name }),
        );
        let skill = "---\ndescription: Helps\n---\nbody\n";
        home.write(format!("{folder}/skills/help/SKILL.md"), skill);
    };
    write(".claude", "mine");
    write("harbor/.claude", "ours");
    assert_eq!(names(&home.knows(), Sort::Skill), ["mine:help"]);

    let folder = home.places.folder.to_string_lossy().into_owned();
    let trusted = json!({ "hasTrustDialogAccepted": true });
    home.write_json(".claude.json", json!({ "projects": { folder: trusted } }));
    assert_eq!(
        names(&home.knows(), Sort::Skill),
        ["mine:help", "ours:help"]
    );

    let off = json!({ "enabledPlugins": { "mine@skills-dir": false } });
    home.write_json(".claude/settings.json", off);
    assert_eq!(names(&home.knows(), Sort::Skill), ["ours:help"]);
}

#[test]
fn only_what_claude_is_told_of_a_skill_is_weighed() {
    let home = Home::new();
    let write = |place: &str, name: &str, head: &str| {
        let text = format!("---\nname: {name}\n{head}\n---\nA long body.\n");
        home.write(format!("{place}/skills/{name}/SKILL.md"), &text);
    };
    write(
        "harbor/.claude",
        "ship",
        "description: Ships it\nwhen_to_use: On Friday",
    );
    write(
        "harbor/.claude",
        "hand",
        "description: x\ndisable-model-invocation: true",
    );
    write("harbor/.claude", "off", "description: x");
    write("harbor/.claude", "short", "description: A long story");
    write("harbor/.claude", "same", "description: of the project");
    write(".claude", "same", "description: of mine");
    let overrides = json!({ "off": "off", "short": "name-only" });
    home.write_json(
        "harbor/.claude/settings.local.json",
        json!({ "skillOverrides": overrides }),
    );
    let known = home.knows();
    let ship = named(&known, "ship");
    assert_eq!(ship.tokens, Some(tokens("ship: Ships it On Friday")));
    assert_eq!(ship.about, "Ships it");
    let hand = named(&known, "hand");
    assert_eq!(hand.loads, Loads::Not(NotLoaded::ByHandOnly));
    let off = named(&known, "off");
    assert_eq!(off.loads, Loads::Not(NotLoaded::SwitchedOff));
    assert_eq!(named(&known, "short").tokens, Some(tokens("short")));
    let same: Vec<(&Owner, &Loads)> = known
        .of(Sort::Skill)
        .filter(|skill| skill.name == "same")
        .map(|skill| (&skill.owner, &skill.loads))
        .collect();
    let second = Loads::Not(NotLoaded::Overshadowed);
    assert_eq!(
        same,
        [(&Owner::Mine, &Loads::AtStart), (&Owner::Project, &second)]
    );
}

#[test]
fn a_server_of_the_project_waits_for_a_yes_and_no_key_of_a_hook_is_told() {
    let home = Home::new();
    let servers = json!({ "crm": { "command": "crm" }, "maps": { "command": "maps" } });
    home.write_json("harbor/.mcp.json", json!({ "mcpServers": servers }));
    let secret = "ghp_0123456789abcdefghijABCDEFGHIJ012345";
    let hook = |command: &str| json!([{ "matcher": "Bash", "hooks": [{ "command": command }] }]);
    let told = json!({
        "enabledMcpjsonServers": ["crm"],
        "hooks": {
            "PreToolUse": hook(&format!("check.sh --token {secret}")),
            "PostToolUse": hook("/tmp/usta-forward post"),
        },
    });
    home.write_json("harbor/.claude/settings.local.json", told);
    let known = home.knows();
    assert_eq!(named(&known, "crm").loads, Loads::AtStart);
    let waits = Loads::Not(NotLoaded::WaitsForApproval);
    assert_eq!(named(&known, "maps").loads, waits);
    let hook = named(&known, "PreToolUse · Bash");
    assert!(hook.about.contains("check.sh") && !hook.about.contains(secret));
    assert_eq!(hook.owner, Owner::MineHere);
    assert_eq!(named(&known, "PostToolUse · Bash").owner, Owner::Usta);
}

#[test]
fn the_index_of_the_memory_is_read_from_the_folder_of_the_repository() {
    let home = Home::new();
    let name: String = home
        .places
        .main
        .to_string_lossy()
        .chars()
        .map(|letter| {
            if letter.is_ascii_alphanumeric() {
                letter
            } else {
                '-'
            }
        })
        .collect();
    let index = format!(".claude/projects/{name}/memory/MEMORY.md");
    home.write(&index, &"- [note](note.md) a line\n".repeat(230));
    let known = home.knows();
    let memory = named(&known, "MEMORY.md");
    let read = "- [note](note.md) a line\n".repeat(200);
    assert_eq!(memory.tokens, Some(tokens(&read)));
    assert_eq!(memory.lines, 230);
}
