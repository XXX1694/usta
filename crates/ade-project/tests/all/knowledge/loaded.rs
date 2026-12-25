use std::fs;
use std::time::{Duration, SystemTime};

use ade_project::knowledge::{
    Included, Loads, NotLoaded, Owner, Places, Seen, SeenAs, Sort, imports,
};
use serde_json::json;

use super::home::{Home, named, names};

#[test]
fn a_session_begins_with_the_files_claude_code_names_in_its_own_order() {
    let mut home = Home::new();
    home.write(".claude/CLAUDE.md", "Answer in short sentences.\n");
    home.write(".claude/rules/style.md", "No jokes.\n");
    home.write("harbor/CLAUDE.md", "Run the tests.\n");
    home.write("harbor/.claude/CLAUDE.md", "Ship on Fridays.\n");
    home.write("harbor/.claude/rules/api.md", "Version every route.\n");
    home.write("harbor/CLAUDE.local.md", "My port is 4001.\n");
    home.write("harbor/AGENTS.md", "Not read beside a CLAUDE.md.\n");
    let scoped = "---\npaths:\n  - \"lib/split/**\"\n---\nOnly here.\n";
    home.write("harbor/.claude/rules/split.md", scoped);
    home.write("harbor/web/CLAUDE.md", "Use the kit.\n");
    home.tree = vec!["CLAUDE.md".to_owned(), "web/CLAUDE.md".to_owned()];
    let known = home.knows();
    let told: Vec<(&str, &Owner, &Loads)> = known
        .of(Sort::Rules)
        .map(|source| (source.name.as_str(), &source.owner, &source.loads))
        .collect();
    let at = |folder: &str| Loads::OnTouch(vec![folder.to_owned()]);
    assert_eq!(
        told,
        [
            ("~/.claude/CLAUDE.md", &Owner::Mine, &Loads::AtStart),
            ("~/.claude/rules/style.md", &Owner::Mine, &Loads::AtStart),
            ("CLAUDE.md", &Owner::Project, &Loads::AtStart),
            (".claude/CLAUDE.md", &Owner::Project, &Loads::AtStart),
            (".claude/rules/api.md", &Owner::Project, &Loads::AtStart),
            (
                ".claude/rules/split.md",
                &Owner::Project,
                &at("lib/split/**")
            ),
            ("CLAUDE.local.md", &Owner::MineHere, &Loads::AtStart),
            ("web/CLAUDE.md", &Owner::Project, &at("web/**")),
        ]
    );
}

#[test]
fn a_file_brings_others_with_it_for_four_steps_and_not_for_a_fifth() {
    let home = Home::new();
    home.write(
        "harbor/CLAUDE.md",
        "# Rules\n\nSee @docs/one.md and `@docs/no.md`.\n",
    );
    home.write("harbor/docs/no.md", "never\n");
    home.write("harbor/docs/one.md", "@two.md\n");
    home.write("harbor/docs/two.md", "```\n@no.md\n```\n@three.md\n");
    home.write("harbor/docs/three.md", "@four.md\n");
    home.write("harbor/docs/four.md", "@five.md and @one.md\n");
    let five = home.write("harbor/docs/five.md", "too far\n");
    let known = home.knows();
    assert_eq!(
        names(&known, Sort::Rules),
        [
            "CLAUDE.md",
            "docs/one.md",
            "docs/two.md",
            "docs/three.md",
            "docs/four.md",
            "docs/five.md",
        ]
    );
    let one = named(&known, "docs/one.md");
    let by = home.places.root.join("CLAUDE.md");
    assert_eq!(one.included, Some(Included { by, line: 3 }));
    let last = named(&known, "docs/five.md");
    assert_eq!(last.loads, Loads::Not(NotLoaded::TooDeep));
    assert_eq!(last.file.as_deref(), Some(five.as_path()));
}

#[test]
fn a_file_from_outside_waits_for_an_approval_unless_it_is_brought_by_my_own_rules() {
    let home = Home::new();
    home.write("harbor/CLAUDE.md", "@~/shared/team.md\n");
    home.write(".claude/CLAUDE.md", "@~/shared/mine.md\n");
    home.write("shared/team.md", "team\n");
    home.write("shared/mine.md", "mine\n");
    let waits = Loads::Not(NotLoaded::WaitsForApproval);
    let known = home.knows();
    assert_eq!(named(&known, "~/shared/team.md").loads, waits);
    assert_eq!(named(&known, "~/shared/mine.md").loads, Loads::AtStart);

    let folder = home.places.folder.to_string_lossy().into_owned();
    let approved = json!({ "hasClaudeMdExternalIncludesApproved": true });
    home.write_json(".claude.json", json!({ "projects": { folder: approved } }));
    let known = home.knows();
    assert_eq!(named(&known, "~/shared/team.md").loads, Loads::AtStart);
}

#[test]
fn agents_md_is_read_alone_or_beside_as_the_settings_say() {
    let home = Home::new();
    home.write(".claude/CLAUDE.md", "Mine does not count.\n");
    home.write("harbor/AGENTS.md", "Everybody reads this.\n");
    assert_eq!(named(&home.knows(), "AGENTS.md").loads, Loads::AtStart);

    home.write("harbor/CLAUDE.local.md", "Now it is not read.\n");
    assert!(!names(&home.knows(), Sort::Rules).contains(&"AGENTS.md"));

    let both = json!({ "instructionFiles": "claude-md-and-agents-md" });
    let configs = json!({ "cc-plugin-agents-md@builtin": { "options": both } });
    home.write_json(".claude/settings.json", json!({ "pluginConfigs": configs }));
    assert!(names(&home.knows(), Sort::Rules).contains(&"AGENTS.md"));
}

#[test]
fn an_excluded_and_a_huge_file_say_why_they_are_not_loaded() {
    let home = Home::new();
    home.write("harbor/CLAUDE.md", "Kept.\n");
    home.write("harbor/.claude/rules/old.md", "Old.\n");
    home.write("harbor/CLAUDE.local.md", &"long ".repeat(1_000_000));
    let excludes = json!({ "claudeMdExcludes": ["**/rules/old.md"] });
    home.write_json("harbor/.claude/settings.local.json", excludes);
    let known = home.knows();
    let old = named(&known, ".claude/rules/old.md");
    assert_eq!(old.loads, Loads::Not(NotLoaded::Excluded));
    let huge = named(&known, "CLAUDE.local.md");
    assert_eq!(huge.loads, Loads::Not(NotLoaded::TooBig));
}

#[test]
fn a_copy_of_the_project_does_not_read_the_rules_twice_but_keeps_my_notes() {
    let home = Home::new();
    home.write("harbor/CLAUDE.md", "The main checkout.\n");
    home.write("harbor/CLAUDE.local.md", "Mine.\n");
    let copy = home.places.root.join(".claude/worktrees/blue");
    home.write("harbor/.claude/worktrees/blue/CLAUDE.md", "The copy.\n");
    let link = format!(
        "gitdir: {}/.git/worktrees/blue\n",
        home.places.root.display()
    );
    home.write("harbor/.claude/worktrees/blue/.git", &link);
    let around = Places::around(&copy, &home.places.home, None);
    assert_eq!((&around.root, &around.main), (&copy, &home.places.root));
    let copy = Home {
        places: Places {
            organization: home.places.organization.clone(),
            ..around
        },
        ..home
    };
    let rules = copy.knows();
    assert_eq!(
        names(&rules, Sort::Rules),
        ["~/harbor/CLAUDE.local.md", "CLAUDE.md"]
    );
}

#[test]
fn what_the_hook_named_wins_over_what_was_expected() {
    let home = Home::new();
    let begun = SystemTime::now() + Duration::from_secs(60);
    let mut seen = Vec::new();
    for name in ["CLAUDE.md", ".claude/rules/a.md", ".claude/rules/b.md"] {
        seen.push(Seen {
            file: home.write(format!("harbor/{name}"), "rule\n"),
            owner: Owner::Project,
            how: SeenAs::Begun,
            at: begun,
        });
    }
    home.write("harbor/.claude/rules/c.md", "rule\n");
    let extra = home.write("elsewhere/extra.md", "extra\n");
    seen.push(Seen {
        file: extra,
        owner: Owner::MineHere,
        how: SeenAs::Begun,
        at: begun,
    });
    let folder = home.places.folder.to_string_lossy().into_owned();
    let trusted = json!({ "hasTrustDialogAccepted": true });
    home.write_json(".claude.json", json!({ "projects": { folder: trusted } }));
    let known = home.knows().settled(&home.places, &seen);
    assert_eq!(named(&known, "CLAUDE.md").seen_at, Some(begun));
    let missed = named(&known, ".claude/rules/c.md");
    assert_eq!(missed.loads, Loads::Not(NotLoaded::Unknown));
    let extra = named(&known, "~/elsewhere/extra.md");
    assert_eq!(
        (&extra.loads, &extra.owner),
        (&Loads::AtStart, &Owner::MineHere)
    );

    let nothing_ran = home.knows().settled(&home.places, &[]);
    let expected = named(&nothing_ran, ".claude/rules/c.md");
    assert_eq!(expected.loads, Loads::AtStart);

    let long_ago = SystemTime::now() - Duration::from_secs(3600);
    for seen in &mut seen {
        seen.at = long_ago;
    }
    let known = home.knows().settled(&home.places, &seen);
    let written_later = named(&known, ".claude/rules/c.md");
    assert_eq!(written_later.loads, Loads::AtStart);
}

#[test]
fn an_address_of_a_person_or_a_name_in_code_brings_nothing() {
    let text = "<!-- @docs/hidden.md -->\nWrite to maria@harbor.test, see @docs/My\\ File.md#top\n~~~\n@docs/code.md\n~~~\n(@docs/no.md)\n";
    let found: Vec<(String, usize)> = imports(text)
        .into_iter()
        .map(|import| (import.path, import.line))
        .collect();
    assert_eq!(found, [("docs/My File.md".to_owned(), 2)]);
}

#[test]
#[cfg(unix)]
fn a_link_to_a_shared_rule_outside_waits_like_an_import() {
    let home = Home::new();
    let shared = home.write("shared/rule.md", "shared\n");
    fs::create_dir_all(home.places.root.join(".claude/rules")).unwrap();
    let link = home.places.root.join(".claude/rules/shared.md");
    std::os::unix::fs::symlink(shared, link).unwrap();
    let known = home.knows();
    let waits = Loads::Not(NotLoaded::WaitsForApproval);
    assert_eq!(named(&known, ".claude/rules/shared.md").loads, waits);
}
