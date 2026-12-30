use ade_project::knowledge::{Price, servers_not_to_start, tokens};
use serde_json::{Value, json};

use super::home::Home;

const OWN: usize = 4_200;

fn trusted(home: &Home, more: Value) {
    let root = home.places.root.to_string_lossy().into_owned();
    let mut here = json!({ "hasTrustDialogAccepted": true });
    for (key, value) in more.as_object().unwrap() {
        here[key] = value.clone();
    }
    let mine = json!({ "clock": { "command": "clock" }, "docs": { "command": "docs" } });
    home.write_json(
        ".claude.json",
        json!({ "mcpServers": mine, "projects": { root: here } }),
    );
}

fn of_the_project(home: &Home, names: &[&str]) {
    let servers: serde_json::Map<String, Value> = names
        .iter()
        .map(|name| ((*name).to_owned(), json!({ "command": name })))
        .collect();
    home.write_json("harbor/.mcp.json", json!({ "mcpServers": servers }));
}

fn told(prices: &[Price]) -> Vec<(String, Option<usize>, bool)> {
    let one = |price: &Price| (price.name.to_owned(), price.tokens, price.is_on());
    prices.iter().map(one).collect()
}

#[test]
fn the_whole_is_the_sum_of_the_servers_that_are_on() {
    let home = Home::new();
    trusted(
        &home,
        json!({
            "enabledMcpjsonServers": ["board"],
            "disabledMcpjsonServers": ["old"],
            "disabledMcpServers": ["docs"],
        }),
    );
    of_the_project(&home, &["board", "old", "new"]);
    let tools = |name: &str, times: usize| {
        let about = "Draws the board and says what stands on it. ".repeat(times);
        json!({ "name": name, "description": about, "input_schema": {} }).to_string()
    };
    let board = tokens(&tools("draw", 30)) + tokens(&tools("wipe", 10));
    let mail = tokens(&tools("send", 3));
    let counted = [
        ("claude.ai Mail".to_owned(), mail),
        ("board".to_owned(), board),
        ("docs".to_owned(), 9_000),
        ("old".to_owned(), 9_000),
    ];
    let known = home.knows();
    let prices = known.prices(&counted, OWN);
    assert_eq!(
        told(&prices.servers),
        [
            ("board".to_owned(), Some(board), true),
            ("claude.ai Mail".to_owned(), Some(mail), true),
            ("clock".to_owned(), None, true),
            ("docs".to_owned(), None, false),
            ("new".to_owned(), None, false),
            ("old".to_owned(), None, false),
        ]
    );
    assert_eq!(prices.whole(), Some(board + mail));
    assert_eq!(prices.without_data(), 1);
}

#[test]
fn nothing_counted_is_no_data_and_not_a_zero() {
    let home = Home::new();
    trusted(&home, json!({}));
    let known = home.knows();
    let prices = known.prices(&[], OWN);
    assert_eq!(prices.whole(), None);
    assert_eq!(prices.without_data(), 2);
}

#[test]
fn a_server_of_a_plugin_is_found_under_the_name_claude_code_gives_it() {
    let home = Home::new();
    let folder = home.places.home.join("cache/sketch");
    let install = json!([{ "scope": "user", "installPath": folder, "version": "1.0.0" }]);
    home.write_json(
        ".claude/plugins/installed_plugins.json",
        json!({ "version": 2, "plugins": { "sketch@shop": install } }),
    );
    home.write_json(
        "cache/sketch/.mcp.json",
        json!({ "board": { "url": "https://b.test" } }),
    );
    let known = home.knows();
    for name in ["plugin:sketch:board", "plugin_sketch_board", "board"] {
        let counted = [(name.to_owned(), 300)];
        let prices = known.prices(&counted, OWN);
        assert_eq!(
            told(&prices.servers),
            [("board".to_owned(), Some(300), true)]
        );
    }
}

#[test]
fn only_what_you_approved_in_a_trusted_folder_may_be_started() {
    let home = Home::new();
    of_the_project(&home, &["board", "old", "new"]);
    assert_eq!(servers_not_to_start(&home.places), None, "not trusted yet");
    trusted(
        &home,
        json!({ "enabledMcpjsonServers": ["board"], "disabledMcpjsonServers": ["old"] }),
    );
    let mut kept = servers_not_to_start(&home.places).unwrap();
    kept.sort();
    assert_eq!(kept, ["new", "old"]);
    home.write("harbor/.mcp.json", "{ broken");
    assert_eq!(servers_not_to_start(&home.places), None);
}
