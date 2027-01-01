use ade_project::knowledge::{Owner, servers_here};
use serde_json::json;

use super::home::Home;

#[test]
fn each_server_is_found_with_its_owner_by_the_name_claude_lists_it_by() {
    let home = Home::new();
    let root = home.places.root.to_string_lossy().into_owned();
    let here = json!({
        "hasTrustDialogAccepted": true,
        "mcpServers": { "assets": { "command": "assets" } },
    });
    let mine = json!({ "clock": { "command": "clock" } });
    home.write_json(
        ".claude.json",
        json!({ "mcpServers": mine, "projects": { root: here } }),
    );
    let shared = json!({ "docs": { "url": "https://docs.example/mcp" } });
    home.write_json("harbor/.mcp.json", json!({ "mcpServers": shared }));
    let folder = home.places.home.join("cache/sketch");
    let install = json!([{ "scope": "user", "installPath": folder, "version": "1.0.0" }]);
    home.write_json(
        ".claude/plugins/installed_plugins.json",
        json!({ "version": 2, "plugins": { "sketch@shop": install } }),
    );
    home.write_json(
        "cache/sketch/.mcp.json",
        json!({ "board": { "command": "board" } }),
    );

    let here = servers_here(&home.places, &["usta"]);
    assert!(here.can_be_counted);
    let owner = |listed: &str| here.source_of(listed).map(|source| source.owner.clone());
    assert_eq!(owner("docs"), Some(Owner::Project));
    assert_eq!(owner("clock"), Some(Owner::Mine));
    assert_eq!(owner("assets"), Some(Owner::MineHere));
    let of_the_plugin = Some(Owner::Plugin("sketch".to_owned()));
    assert_eq!(owner("plugin:sketch:board"), of_the_plugin);
    assert_eq!(owner("board"), of_the_plugin, "the bare name finds it too");
    assert_eq!(owner("usta"), Some(Owner::Usta));
    assert_eq!(owner("claude.ai Mail"), None);
    assert_eq!(owner("plugin:other:board"), None);
}

#[test]
fn a_folder_nobody_trusted_is_not_to_be_counted() {
    let home = Home::new();
    let shared = json!({ "docs": { "url": "https://docs.example/mcp" } });
    home.write_json("harbor/.mcp.json", json!({ "mcpServers": shared }));
    let here = servers_here(&home.places, &[]);
    assert!(!here.can_be_counted);
    assert_eq!(here.sources.len(), 1);
}
