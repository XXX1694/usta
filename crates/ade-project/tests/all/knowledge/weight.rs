use ade_project::knowledge::{Owner, Shares, Sort, about, tokens};
use serde_json::json;

use super::home::{Home, TOLD, named};

#[test]
fn russian_letters_weigh_more_than_english_ones() {
    let text = format!("{}{}", "ж".repeat(2_200), "j".repeat(2_800));
    assert_eq!(tokens(&text), 2_000);
    assert_eq!(tokens(""), 0);
}

#[test]
fn a_weight_is_told_with_two_figures() {
    let told = [7, 99, 104, 2_349, 6_874, 55_123, 99_600].map(about);
    assert_eq!(told, [7, 99, 100, 2_300, 6_900, 55_000, 100_000]);
}

#[test]
fn a_note_for_people_and_the_head_of_a_file_weigh_nothing() {
    let home = Home::new();
    let text =
        "---\ntitle: x\n---\n<!-- for\npeople -->\nRun the tests.\n```\n<!-- kept -->\n```\n";
    home.write("harbor/CLAUDE.md", text);
    let known = home.knows();
    let rules = named(&known, "CLAUDE.md");
    let said = "Run the tests.\n```\n<!-- kept -->\n```";
    assert_eq!(rules.tokens, Some(tokens(said)));
    assert_eq!(rules.lines, 9);
}

#[test]
fn the_four_parts_make_the_first_request_of_the_last_session() {
    let home = Home::new();
    home.write("harbor/CLAUDE.md", &"rule ".repeat(560));
    let known = home.knows();
    let ours = named(&known, "CLAUDE.md").tokens.unwrap();
    let usta = tokens(TOLD);
    assert_eq!(
        known.shares(Some(55_000)),
        Shares {
            ours,
            plugins: 0,
            usta,
            rest: 55_000 - ours - usta,
        }
    );
    assert_eq!(known.shares(Some(55_000)).whole(), 55_000);
    assert_eq!(known.shares(Some(10)).rest, 0);
    assert_eq!(known.shares(None).rest, 0);
}

#[test]
fn what_usta_adds_is_told_like_everything_else() {
    let known = Home::new().knows();
    let told = named(&known, "orchestrator");
    assert_eq!((told.sort, &told.owner), (Sort::Told, &Owner::Usta));
    assert_eq!(told.tokens, Some(tokens(TOLD)));
}

#[test]
fn many_skills_weigh_no_more_than_claude_code_gives_them() {
    let home = Home::new();
    for number in 0..40 {
        let about = "what it does ".repeat(80);
        let text = format!("---\nname: s{number}\ndescription: {about}\n---\nbody\n");
        home.write(format!(".claude/skills/s{number}/SKILL.md"), &text);
    }
    let known = home.knows();
    assert_eq!(known.weight_of(Sort::Skill), 2_000);
    let shares = known.shares(None);
    assert_eq!(shares.ours, 2_000);
    home.write_json(
        ".claude/settings.json",
        json!({ "skillListingBudgetFraction": 0.02 }),
    );
    assert_eq!(home.knows().weight_of(Sort::Skill), 4_000);
}
