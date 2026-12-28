use ade_mcp::{catalog, drawing};

const OF_THE_MAC: [&str; 7] = [
    "lid", "sleep", "awake", "power", "battery", "setting", "prefs",
];

#[test]
fn no_tool_an_agent_can_call_reaches_the_sleep_of_the_mac_or_the_settings_of_usta() {
    let tools = catalog::entries().into_iter().chain(drawing::entries());
    let mut seen = 0;
    for tool in tools {
        let all = format!("{} {} {}", tool.name, tool.about, tool.input).to_lowercase();
        let words = all.split(|sign: char| !sign.is_ascii_alphabetic());
        let reaches: Vec<&str> = words.filter(|word| OF_THE_MAC.contains(word)).collect();
        assert_eq!(reaches, Vec::<&str>::new(), "{}", tool.name);
        seen += 1;
    }
    assert!(seen > 20, "the tools of an agent were read: {seen}");
}
