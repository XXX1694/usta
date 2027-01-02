use ade_words::{ALL, Entry, Tongue};

const OF_APPLE_OR_A_PLAN: [&str; 3] = [
    "fault::no_team_to_sign",
    "fault::choose_the_team",
    "phone::which_plans",
];

fn said(entry: &Entry, tongue: Tongue) -> String {
    let at = Tongue::ALL.iter().position(|known| *known == tongue);
    at.map_or_else(String::new, |at| entry.said[at].join(" ").to_lowercase())
}

fn has(text: &str, word: &str) -> bool {
    text.split(|letter: char| !letter.is_alphanumeric())
        .any(|known| known == word)
}

fn names_the_agents(entry: &Entry) -> bool {
    let english = said(entry, Tongue::English);
    let area = entry.name.split(':').next().unwrap_or_default();
    let of_agents = has(&english, "agent") || has(&english, "agents");
    let of_commands = english.contains("command");
    matches!(area, "team" | "crew") || has(&english, "team") || (of_agents && !of_commands)
}

#[test]
fn the_word_for_a_command_never_names_the_agents() {
    let mixed: Vec<String> = ALL
        .iter()
        .filter(|entry| !OF_APPLE_OR_A_PLAN.contains(&entry.name))
        .filter(|entry| names_the_agents(entry))
        .filter(|entry| {
            let kazakh = said(entry, Tongue::Kazakh);
            said(entry, Tongue::Russian).contains("команд")
                || kazakh.contains("команда")
                || has(&kazakh, "топ")
                || has(&kazakh, "топты")
        })
        .map(|entry| format!("{}: {}", entry.name, said(entry, Tongue::Russian)))
        .collect();
    assert!(mixed.is_empty(), "{mixed:#?}");
}
