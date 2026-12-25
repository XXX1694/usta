use std::time::Duration;

use ade_project::knowledge::{About, Clash, Manager, Measure, keep_quiet, kept_quiet};
use serde_json::json;

use super::home::Home;

fn abouts(found: &[Clash]) -> Vec<&About> {
    found.iter().map(|clash| &clash.about).collect()
}

fn with_rules(rules: &str) -> Home {
    let home = Home::new();
    home.write("harbor/CLAUDE.md", rules);
    home
}

fn with_two(mine: &str, project: &str) -> Vec<Clash> {
    let home = with_rules(project);
    home.write(".claude/CLAUDE.md", mine);
    home.clashes(&[])
}

#[test]
fn a_yes_and_a_no_about_one_command_quarrel() {
    let found = with_two(
        "# Style\n\nNever run `make fmt`.\n",
        "Rules.\n\n- Always run `make fmt`, then commit\n",
    );
    let what = "make fmt".to_owned();
    assert_eq!(abouts(&found), [&About::Opposed { what }]);
    let spots: Vec<(&str, usize, &str)> = found[0]
        .spots
        .iter()
        .map(|spot| (spot.name.as_str(), spot.line, spot.text.as_str()))
        .collect();
    assert_eq!(
        spots,
        [
            ("~/.claude/CLAUDE.md", 3, "Never run `make fmt`."),
            ("CLAUDE.md", 3, "- Always run `make fmt`, then commit"),
        ]
    );
    let russian = with_two(
        "Никогда не запускай `make fmt`.\n",
        "Всегда запускай `make fmt`.\n",
    );
    assert_eq!(russian.len(), 1);
}

#[test]
fn a_yes_with_a_condition_or_under_a_heading_of_noes_does_not_quarrel() {
    for (mine, project) in [
        ("Never use `unwrap`.\n", "Always use `unwrap` in tests.\n"),
        (
            "Never run `make fmt` unless asked.\n",
            "Always run `make fmt`.\n",
        ),
        (
            "Never run `make fmt`.\n",
            "# Never do\n\n- Always run `make fmt`\n",
        ),
        ("Never run `make fmt`.\n", "Always run `make lint`.\n"),
        ("Never use `git` to undo work.\n", "Always use `git`.\n"),
        (
            "Never run `make fmt`.\n",
            "```\nAlways run `make fmt`\n```\n",
        ),
    ] {
        assert_eq!(
            abouts(&with_two(mine, project)),
            Vec::<&About>::new(),
            "{mine}{project}"
        );
    }
    let parts = "# One\nNever run `make fmt`.\n# Two\nAlways run `make fmt`.\n";
    assert!(with_rules(parts).clashes(&[]).is_empty());
}

#[test]
fn a_forbidden_command_that_the_settings_allow_is_told_with_its_line() {
    let home = with_rules("Do not run `npm publish`.\nNever run `npm unpublish`.\n");
    let settings =
        "{\n  \"permissions\": {\n    \"allow\": [\n      \"Bash(npm publish:*)\"\n    ]\n  }\n}\n";
    home.write("harbor/.claude/settings.json", settings);
    let found = home.clashes(&[]);
    let command = "npm publish".to_owned();
    assert_eq!(abouts(&found), [&About::Allowed { command }]);
    let allow = &found[0].spots[1];
    assert_eq!(
        (allow.name.as_str(), allow.line),
        (".claude/settings.json", 4)
    );

    let asks = json!({ "permissions": { "ask": ["Bash(npm publish:*)"] } });
    home.write_json("harbor/.claude/settings.local.json", asks);
    assert!(home.clashes(&[]).is_empty());
}

#[test]
fn a_path_that_is_not_there_is_told_and_a_likely_one_is_not() {
    let mut home = with_rules(
        "Prices live in `src/price.ts`, the cart in `src/cart.ts:12`.\n\
         The build leaves `src/made.ts`.\n\
         Create `src/new.ts` for a page.\n\
         A test is `src/x.ts`, all are `src/*.ts`, docs `lib/none.ts`.\n\
         See @docs/api.md and ask @maria.\n",
    );
    home.has(&["src/Price.ts", "docs/readme.md"]);
    let found = home.clashes(&["src/made.ts"]);
    let gone = |path: &str| About::NoFile {
        path: path.to_owned(),
    };
    assert_eq!(abouts(&found), [&gone("docs/api.md"), &gone("src/cart.ts")]);
    assert_eq!(found[1].spots[0].line, 1);
}

#[test]
fn a_path_told_from_a_folder_further_down_is_there() {
    let mut home = Home::new();
    let rules = "Read `docs/plan.md` and `docs/none.md`, see @README.md\n";
    home.write("harbor/packages/web/CLAUDE.md", rules);
    home.has(&[
        "docs/index.md",
        "packages/web/CLAUDE.md",
        "packages/web/README.md",
        "packages/web/docs/plan.md",
    ]);
    let path = "docs/none.md".to_owned();
    assert_eq!(abouts(&home.clashes(&[])), [&About::NoFile { path }]);
}

#[test]
fn a_path_in_the_repository_of_somebody_else_is_not_ours_to_find() {
    let ours = "# Ours\nThe cart is `src/cart.ts`.\n";
    let theirs = "# Theirs\nThe site is another repo.\nIts cart is `src/their.ts`.\n";
    let named = "# Names\nLike Prettier's `src/main/core.js` it cuts.\n";
    let told = "# Copy\nThe copy lives in `Harbor/site`.\n\n| here | `src/copy.ts` |\n";
    let mut home = with_rules(&format!("{ours}{theirs}{named}{told}"));
    home.has(&["src/price.ts"]);
    let path = "src/cart.ts".to_owned();
    assert_eq!(abouts(&home.clashes(&[])), [&About::NoFile { path }]);
}

#[test]
fn a_command_that_nobody_wrote_is_told() {
    let mut home = with_rules(
        "Run `npm run lint` and `npm run test`.\nThen `make ship`, `make fmt` and `just go`.\n\
         In `web/` run `npm run dev`.\n```bash\n$ make deploy\nmake -C web all\n```\n",
    );
    home.write_json(
        "harbor/package.json",
        json!({ "scripts": { "test": "vitest" } }),
    );
    home.write(
        "harbor/Makefile",
        "VERSION := 1\n.PHONY: fmt\nfmt lint: deps\n\tgofmt\n",
    );
    home.write("harbor/web/index.html", "");
    home.has(&["package.json", "Makefile", "web/index.html"]);
    let found = home.clashes(&[]);
    let gone = |command: &str, place: &str| About::NoCommand {
        command: command.to_owned(),
        place: place.to_owned(),
    };
    assert_eq!(
        abouts(&found),
        [
            &gone("npm run lint", "package.json"),
            &gone("make ship", "Makefile"),
            &gone("make deploy", "Makefile"),
        ]
    );
    home.write("harbor/Makefile", "include common.mk\n");
    assert_eq!(home.clashes(&[]).len(), 1);
}

#[test]
fn another_package_manager_is_told_after_three_commands_and_no_right_one() {
    let three = "`npm install`\n`npm test`\n`npm start`\n";
    let home = with_rules(three);
    home.write("harbor/pnpm-lock.yaml", "");
    let other = About::OtherManager {
        said: Manager::Npm,
        used: Manager::Pnpm,
    };
    assert_eq!(abouts(&home.clashes(&[])), [&other]);
    for quiet in [
        "`npm install`\n`npm publish`\n`npm view harbor`\n".to_owned(),
        format!("{three}`pnpm install`\n"),
    ] {
        home.write("harbor/CLAUDE.md", &quiet);
        assert!(home.clashes(&[]).is_empty(), "{quiet}");
    }
    home.write("harbor/CLAUDE.md", three);
    home.write("harbor/package-lock.json", "{}");
    assert!(home.clashes(&[]).is_empty());
}

#[test]
fn two_numbers_for_one_measure_are_told_when_they_speak_of_the_same_language() {
    let numbers = |of, first, second| About::Numbers { of, first, second };
    for (mine, project, told) in [
        (
            "Keep lines under 80 characters.\n",
            "Line length is 100.\n",
            numbers(Measure::LineLength, 80, 100),
        ),
        (
            "Indent with 2 spaces.\n",
            "Отступ 4 пробела.\n",
            numbers(Measure::Indent, 2, 4),
        ),
        (
            "Файлы до 400 строк.\n",
            "Keep files under 300 lines.\n",
            numbers(Measure::FileLength, 400, 300),
        ),
    ] {
        assert_eq!(abouts(&with_two(mine, project)), [&told]);
    }
    for (mine, project) in [
        (
            "Indent Python with 4 spaces.\n",
            "Indent YAML with 2 spaces.\n",
        ),
        ("Keep lines under 80 characters.\n", "Line length is 80.\n"),
        (
            "Files stay under 300 lines.\n",
            "Functions in a file stay under 100 lines.\n",
        ),
        (
            "Lines are 80 characters, 100 at most.\n",
            "Line length is 120.\n",
        ),
    ] {
        assert!(with_two(mine, project).is_empty(), "{mine}{project}");
    }
}

#[test]
fn a_rule_for_files_that_are_gone_is_dead() {
    let mut home = Home::new();
    let rule = |paths: &str| format!("---\npaths:\n{paths}---\nText.\n");
    home.write("harbor/.claude/rules/old.md", &rule("  - \"lib/old/**\"\n"));
    home.write(
        "harbor/.claude/rules/new.md",
        &rule("  - \"gone/**\"\n  - \"*.{ts,tsx}\"\n"),
    );
    home.write("harbor/.claude/rules/folder.md", &rule("  - lib\n"));
    assert!(home.clashes(&[]).is_empty());
    home.has(&["lib/split/one.ts"]);
    let found = home.clashes(&[]);
    let pattern = "lib/old/**".to_owned();
    assert_eq!(abouts(&found), [&About::Dead { pattern }]);
    assert_eq!(found[0].spots[0].line, 3);
}

#[test]
fn the_same_sentence_in_two_files_is_told_once_for_the_two() {
    let first = "Every public function has a test beside it.\n";
    let second = "Migrations are written by hand and reviewed.\n";
    let found = with_two(
        &format!("- {first}\n{second}"),
        &format!("{first}\n* {second}# Every public function has a test beside it.\n"),
    );
    assert_eq!(abouts(&found), [&About::Twice { more: 1 }]);
    let short = with_two("Run the tests.\n", "Run the tests.\n");
    assert!(short.is_empty());
    let code = "```\nEvery public function has a test beside it.\n```\n";
    assert!(with_two(first, code).is_empty());
}

#[test]
fn what_is_too_long_to_be_followed_is_told_last() {
    let home = with_rules(&"One short rule.\n".repeat(200));
    home.write(".claude/CLAUDE.md", &"word ".repeat(8_000));
    home.write(
        "harbor/.claude/rules/fine.md",
        &"One short rule.\n".repeat(199),
    );
    let found = home.clashes(&[]);
    let letters = About::ManyLetters {
        letters: 40_000,
        advice: 40_000,
    };
    let lines = About::ManyLines {
        lines: 200,
        advice: 200,
    };
    assert_eq!(abouts(&found), [&letters, &lines]);
}

#[test]
fn a_hidden_quarrel_comes_back_when_one_of_its_lines_changes() {
    let quarrel = |mine: &str| with_two(mine, "Always run `make fmt`.\n").remove(0).mark();
    let before = quarrel("Never run `make fmt`.\n");
    assert_eq!(before, quarrel("\n\nNever run `make fmt`.\n"));
    assert_ne!(before, quarrel("You never run `make fmt`.\n"));
    let grown = |lines: usize| {
        with_rules(&"A rule.\n".repeat(lines))
            .clashes(&[])
            .remove(0)
    };
    assert_eq!(grown(210).mark(), grown(260).mark());
}

#[test]
fn what_the_person_hid_stays_hidden_for_this_project_only() {
    let home = tempfile::tempdir().unwrap();
    assert!(kept_quiet(home.path(), "harbor").is_empty());
    for mark in ["one", "two", "one"] {
        keep_quiet(home.path(), "harbor", mark).unwrap();
    }
    let mut kept: Vec<String> = kept_quiet(home.path(), "harbor").into_iter().collect();
    kept.sort();
    assert_eq!(kept, ["one", "two"]);
    assert!(kept_quiet(home.path(), "bay").is_empty());
}

#[test]
#[ignore = "measures the speed"]
fn sharp_a_hundred_files_are_compared_in_a_fifth_of_a_second() {
    let mut home = with_rules("Rules of the harbor.\n");
    for file in 0..100 {
        let rules: String = (0..150)
            .map(|line| {
                format!("- Rule {line} of {file}: run `make t{line}` for `src/f{line}.rs`\n")
            })
            .collect();
        home.write(format!("harbor/.claude/rules/r{file}.md"), &rules);
    }
    home.write("harbor/Makefile", "fmt:\n");
    home.tree = (0..5_000).map(|file| format!("src/f{file}.rs")).collect();
    let (found, took) = home.clashes_in(&[]);
    assert!(!found.is_empty());
    println!("a hundred files: {took:?}");
    assert!(took < Duration::from_millis(200), "{took:?}");
}
