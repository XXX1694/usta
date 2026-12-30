use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const LISTS: [&str; 2] = ["docs/CRATES.md", "CLAUDE.md"];
const HEAD: &str = "| Crate | Responsibility |";

fn read(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn members(manifest: &str) -> Vec<String> {
    let (_, after) = manifest.split_once("members = [").expect("no members");
    let (inside, _) = after.split_once(']').expect("the members never end");
    inside
        .split('"')
        .skip(1)
        .step_by(2)
        .filter_map(|member| member.rsplit('/').next())
        .map(str::to_owned)
        .collect()
}

fn listed(text: &str) -> Vec<String> {
    let (_, table) = text.split_once(HEAD).expect("no table of crates");
    table
        .lines()
        .skip(1)
        .take_while(|line| line.starts_with('|'))
        .filter_map(|line| line.strip_prefix("| `")?.split('`').next())
        .map(str::to_owned)
        .collect()
}

fn faults(members: &[String], listed: &[String]) -> Vec<String> {
    let known: BTreeSet<_> = members.iter().collect();
    let named: BTreeSet<_> = listed.iter().collect();
    let missing = known
        .difference(&named)
        .map(|of| format!("{of} is missing"));
    let unknown = named
        .difference(&known)
        .map(|of| format!("{of} is no member"));
    let twice = named
        .iter()
        .filter(|name| listed.iter().filter(|other| other == *name).count() > 1)
        .map(|of| format!("{of} stands twice"));
    missing.chain(unknown).chain(twice).collect()
}

fn names(of: &[&str]) -> Vec<String> {
    of.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn every_member_of_the_workspace_stands_once_in_both_lists() {
    let members = members(&read("Cargo.toml"));
    assert!(members.len() > 10, "only {} members", members.len());
    for list in LISTS {
        let found = faults(&members, &listed(&read(list)));
        assert!(found.is_empty(), "{list}: {found:?}");
    }
}

#[test]
fn a_gap_a_double_and_a_stranger_in_a_list_are_found() {
    let members = names(&["ade-core", "ade-git", "ade-ui"]);
    assert!(faults(&members, &members).is_empty());
    let list = "| Crate | Responsibility |\n| - | - |\n| `ade-core` | `ade-git` |\n\
                | `ade-ui` | A |\n| `ade-ui` | B |\n| `ade-old` | C |\n\n| `ade-git` | D |\n";
    assert_eq!(
        faults(&members, &listed(list)),
        [
            "ade-git is missing",
            "ade-old is no member",
            "ade-ui stands twice"
        ]
    );
}
