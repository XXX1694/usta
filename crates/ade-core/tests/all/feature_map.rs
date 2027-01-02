use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const HEADINGS: [&str; 4] = [
    "Sub-features",
    "How to get to it (user POV)",
    "Driving it with the driver",
    "Gotchas",
];
const JOURNEYS: &str = "multi-surface-journeys";
const NO_TEST: &str = "none";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    let path = root().join(path);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn skill(path: &str) -> String {
    read(&format!(".claude/skills/verify-usta/{path}"))
}

fn names_in(folder: &str, ending: &str) -> BTreeSet<String> {
    fs::read_dir(root().join(folder))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter_map(|name| name.strip_suffix(ending).map(str::to_owned))
        .collect()
}

fn features() -> BTreeSet<String> {
    let folder = ".claude/skills/verify-usta/references/features";
    let mut files = names_in(folder, ".md");
    assert!(files.remove("README"), "the map has no list");
    files
}

fn map_of(feature: &str) -> String {
    skill(&format!("references/features/{feature}.md"))
}

fn quoted(text: &str) -> impl Iterator<Item = &str> {
    text.split('`').skip(1).step_by(2)
}

fn between<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
    let (_, after) = text.split_once(from).unwrap_or_else(|| panic!("no {from}"));
    after.split_once(to).map_or(after, |(inside, _)| inside)
}

fn sub_features(map: &str) -> BTreeSet<String> {
    between(map, "## Sub-features", "\n## ")
        .lines()
        .filter_map(|line| line.strip_prefix("- `")?.split('`').next())
        .map(str::to_owned)
        .collect()
}

struct Row {
    feature: String,
    name: String,
    since: String,
    test: String,
}

fn rows(sources: &str) -> Vec<Row> {
    let mut feature = String::new();
    let mut rows = Vec::new();
    for line in sources.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            name.clone_into(&mut feature);
        } else if line.starts_with("| `") {
            let cells: Vec<_> = line.split('|').map(str::trim).collect();
            let cell = |at: usize| cells[at].trim_matches('`').to_owned();
            rows.push(Row {
                feature: feature.clone(),
                name: cell(1),
                since: cell(2),
                test: cell(3),
            });
        }
    }
    rows
}

fn all_text_in(folder: &str) -> String {
    let files = names_in(folder, ".rs");
    let texts = files
        .iter()
        .map(|name| read(&format!("{folder}/{name}.rs")));
    texts.collect::<Vec<_>>().join("\n")
}

fn literals(line: &str) -> impl Iterator<Item = &str> {
    line.split('"').skip(1).step_by(2)
}

struct Ids {
    whole: BTreeSet<String>,
    begun: BTreeSet<String>,
}

impl Ids {
    fn of_the_window() -> Self {
        let ids = all_text_in("crates/ade-ui/src/ids");
        let named = |line: &&str| !line.starts_with("pub const") || line.contains("_TABS: ");
        let owned = |line: &str| literals(line).map(str::to_owned).collect::<Vec<_>>();
        Self {
            whole: ids.lines().flat_map(owned).collect(),
            begun: ids.lines().filter(named).flat_map(owned).collect(),
        }
    }

    fn has(&self, id: &str) -> bool {
        let grows = |begin: &String| id.starts_with(&format!("{begin}-"));
        self.whole.contains(id) || self.begun.iter().any(grows)
    }
}

fn pointed_at(said: &str) -> impl Iterator<Item = &str> {
    let ends = |it: char| !(it.is_ascii_alphanumeric() || it == '-');
    let ids = said.split("id:").skip(1);
    ids.filter_map(move |id| id.split(ends).next())
}

#[test]
fn the_list_of_the_map_names_every_file_once_and_nothing_else() {
    let list = map_of("README");
    let named: Vec<_> = list
        .lines()
        .filter_map(|line| line.strip_prefix("- [")?.split(']').next())
        .map(str::to_owned)
        .collect();
    assert_eq!(named.iter().cloned().collect::<BTreeSet<_>>(), features());
    assert_eq!(named.len(), features().len(), "a file is named twice");
}

#[test]
fn every_feature_is_told_under_the_same_four_headings() {
    for feature in features().iter().filter(|name| *name != JOURNEYS) {
        let map = map_of(feature);
        let headings: Vec<_> = map
            .lines()
            .filter_map(|it| it.strip_prefix("## "))
            .collect();
        assert_eq!(headings, HEADINGS, "{feature}");
        assert!(!sub_features(&map).is_empty(), "{feature} can do nothing");
    }
}

#[test]
fn every_sub_feature_has_its_version_and_its_test() {
    let rows = rows(&skill("references/sources.md"));
    for feature in features().iter().filter(|name| *name != JOURNEYS) {
        let of_the_feature = rows.iter().filter(|row| row.feature == *feature);
        let listed: BTreeSet<_> = of_the_feature.map(|row| row.name.clone()).collect();
        assert_eq!(listed, sub_features(&map_of(feature)), "{feature}");
    }
    for row in rows.iter().filter(|row| row.test != NO_TEST) {
        let (file, test) = row.test.split_once("::").unwrap();
        let source = read(&format!("crates/{file}"));
        let told = format!("fn {test}(");
        assert!(source.contains(&told), "{} is held by no {test}", row.name);
    }
}

#[test]
fn every_folder_the_map_points_at_is_there() {
    let sources = skill("references/sources.md");
    let code = sources.lines().filter_map(|it| it.strip_prefix("Code: "));
    for path in code.flat_map(quoted) {
        let place = root().join("crates").join(path);
        assert!(place.exists() || root().join(path).exists(), "{path}");
    }
}

#[test]
fn a_door_is_told_as_shut_exactly_while_it_is() {
    let doors = read("crates/ade-ui/src/closed.rs");
    let shut: BTreeSet<_> = between(&doors, "const SHUT_IN_A_RELEASE: &[Part] = &[", "]")
        .split(',')
        .filter_map(|part| part.trim().strip_prefix("Part::"))
        .map(str::to_owned)
        .collect();
    let list = map_of("README");
    let told: BTreeSet<_> = between(&list, "| Door |", "\n## ")
        .lines()
        .filter_map(|line| line.strip_prefix("| `")?.split('`').next())
        .map(str::to_owned)
        .collect();
    assert_eq!(told, shut);
    let is_a_door = |since: &String| !since.starts_with(|first: char| first.is_ascii_digit());
    let rows = rows(&skill("references/sources.md"));
    let marked = rows.into_iter().map(|row| row.since).filter(is_a_door);
    assert_eq!(marked.collect::<BTreeSet<_>>(), shut);
}

#[test]
fn every_scene_script_and_id_of_a_recipe_exists() {
    let scenes = read("crates/ade-core/src/demo/scene/mod.rs");
    let scripts = names_in("scripts/shots", ".txt");
    let ids = Ids::of_the_window();
    for feature in features() {
        let map = map_of(&feature);
        for said in quoted(&map) {
            for id in pointed_at(said) {
                assert!(ids.has(id), "{feature} points at {id}");
            }
            if let Some(script) = said.strip_suffix(".txt") {
                let script = script.trim_start_matches("scripts/shots/");
                assert!(scripts.contains(script), "{feature} plays {script}");
            }
        }
        let after = |word| map.split(word).skip(1).collect::<Vec<_>>();
        for told in after("cene `").into_iter().chain(after("cenes `")) {
            let of_a_line = told.lines().next().unwrap();
            let scene = of_a_line.split('`').next().unwrap();
            let is_there = scenes.contains(&format!("\"{scene}\"")) || scene == "minute";
            assert!(is_there, "{feature} opens {scene}");
        }
    }
}

#[test]
fn every_id_an_order_of_a_picture_points_at_exists() {
    let ids = Ids::of_the_window();
    for folder in ["scripts/shots", "scripts/shots/map", "scripts/shots/first"] {
        for name in names_in(folder, ".txt") {
            let script = read(&format!("{folder}/{name}.txt"));
            let orders = script.lines().filter(|line| !line.starts_with('#'));
            for id in orders.flat_map(pointed_at) {
                assert!(ids.has(id), "{folder}/{name}.txt points at {id}");
            }
        }
    }
}

#[test]
fn every_feature_can_be_played_or_says_why_not() {
    for feature in features().iter().filter(|name| *name != JOURNEYS) {
        let map = map_of(feature);
        let script = root().join(format!("scripts/shots/map/{feature}.txt"));
        let has_none = map.lines().any(|line| line.starts_with("No picture: "));
        assert_ne!(script.exists(), has_none, "{feature}");
        let told = format!("`scripts/play.sh feature {feature}`");
        assert_eq!(map.contains(&told), !has_none, "{feature}");
    }
}

#[test]
fn every_picture_of_the_map_has_a_stage_that_is_there() {
    let scenes = read("crates/ade-core/src/demo/scene/mod.rs");
    for name in names_in("scripts/shots/map", ".txt") {
        assert!(features().contains(&name), "{name} is no feature");
        let script = read(&format!("scripts/shots/map/{name}.txt"));
        let head = script.lines().next().unwrap_or_default();
        if let Some(scene) = head.strip_prefix("# scene ") {
            let told = format!("=> \"{scene}\",");
            assert!(
                scene == "minute" || scenes.contains(&told),
                "{name} stages {scene}"
            );
        } else {
            let ground = head.strip_prefix("# ground ").unwrap();
            let made = root().join(format!("scripts/shots/ground/{ground}.sh"));
            assert!(made.exists(), "{name} stands on {ground}");
        }
    }
}

fn options_of(program: &str, asked: &[&str]) -> BTreeSet<String> {
    let told = Command::new(root().join(program)).args(asked).output();
    let told = told.unwrap_or_else(|error| panic!("{program}: {error}"));
    assert!(told.status.success(), "{told:?}");
    options_in(&String::from_utf8_lossy(&told.stdout))
}

fn options_in(text: &str) -> BTreeSet<String> {
    let is_of_a_name = |letter: char| letter.is_ascii_lowercase() || letter == '-';
    let words = text.split(|letter: char| !is_of_a_name(letter));
    let options = words.filter(|word| word.starts_with("--") && word.len() > 2);
    options.map(str::to_owned).collect()
}

#[test]
fn every_option_the_skill_names_is_one_the_command_takes() {
    let (play, walk) = ("scripts/play.sh", "scripts/map-walk.sh");
    let mut of_the_play = options_of(play, &["scene", "--help"]);
    of_the_play.extend(options_of(play, &["steps", "--help"]));
    let of_the_walk = options_of(walk, &["--help"]);
    assert!(of_the_play.contains("--as-it-is") && of_the_walk.contains("--quick"));
    let told = [
        "SKILL.md",
        "references/features/README.md",
        "references/daily-walk.md",
    ];
    for file in told {
        let text = skill(file);
        for said in quoted(&text).flat_map(str::lines).map(str::trim) {
            let known: Vec<_> = match said {
                said if said.starts_with(play) => of_the_play.iter().collect(),
                said if said.starts_with(walk) => of_the_walk.iter().collect(),
                said if said.starts_with("--") => of_the_play.union(&of_the_walk).collect(),
                _ => continue,
            };
            for option in options_in(said) {
                assert!(
                    known.contains(&&option),
                    "{file} promises `{option}` in `{said}`"
                );
            }
        }
    }
}
