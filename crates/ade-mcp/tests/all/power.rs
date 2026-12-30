use ade_mcp::{catalog, drawing};

const OF_THE_MAC: [&str; 8] = [
    "lid",
    "sleep",
    "awake",
    "power",
    "batter",
    "clamshell",
    "macbook",
    "pref",
];
const BUT: [&str; 2] = ["prefix", "prefer"];
const OF_USTA: [&str; 2] = ["usta", "setting"];

fn words(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let words = lower.split(|sign: char| !sign.is_ascii_alphabetic());
    words.map(str::to_owned).collect()
}

fn reaches(text: &str) -> Vec<String> {
    let words = words(text);
    let begins = |word: &String, stems: &[&str]| stems.iter().any(|stem| word.starts_with(stem));
    let of_the_mac = |word: &&String| match word.as_str() {
        "lid" | "lids" => true,
        word if word.starts_with("lid") => false,
        _ => begins(word, &OF_THE_MAC) && !BUT.contains(&word.as_str()),
    };
    let mut found: Vec<String> = words.iter().filter(of_the_mac).cloned().collect();
    let names_all = OF_USTA
        .iter()
        .all(|stem| words.iter().any(|word| word.starts_with(stem)));
    if names_all {
        found.push(OF_USTA.join(" and "));
    }
    found
}

#[test]
fn no_tool_an_agent_can_call_reaches_the_sleep_of_the_mac_or_the_settings_of_usta() {
    let tools = catalog::entries().into_iter().chain(drawing::entries());
    let mut seen = 0;
    for tool in tools {
        let all = format!("{} {} {}", tool.name, tool.about, tool.input);
        assert_eq!(reaches(&all), Vec::<String>::new(), "{}", tool.name);
        seen += 1;
    }
    assert!(seen > 20, "the tools of an agent were read: {seen}");
}

#[test]
fn a_tool_that_would_reach_them_is_seen_however_it_is_worded() {
    for told in [
        "Changes the settings of Usta so that a closed MacBook stays up all night",
        "Keep the Mac awake",
        "prevents sleeping",
        "Sets a preference of Usta",
        "switch_lid",
        "On battery too",
    ] {
        assert_ne!(reaches(told), Vec::<String>::new(), "{told}");
    }
    for told in [
        "Stop a run. Its devices get their settings back.",
        "A valid prefix of the slide",
        "What Usta shows on the device",
    ] {
        assert_eq!(reaches(told), Vec::<String>::new(), "{told}");
    }
}
