use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn links(text: &str) -> Vec<&str> {
    let after = text.split("](").skip(1);
    after.filter_map(|rest| rest.split(')').next()).collect()
}

fn anchor_of(title: &str) -> String {
    title
        .trim_start_matches(['#', ' '])
        .to_lowercase()
        .replace(' ', "-")
}

#[test]
fn the_guide_for_newcomers_leads_only_to_what_is_there() {
    let guide = fs::read_to_string(root().join("CONTRIBUTING.md")).unwrap();
    let titles = guide.lines().filter(|line| line.starts_with('#'));
    let anchors: Vec<String> = titles.map(anchor_of).collect();
    for link in links(&guide) {
        match link.strip_prefix('#') {
            Some(anchor) => assert!(anchors.contains(&anchor.to_owned()), "{link}"),
            None if link.starts_with("https://") => {}
            None => assert!(root().join(link).is_file(), "{link}"),
        }
    }
    for readme in ["README.md", "README.ru.md", "README.kk.md"] {
        let text = fs::read_to_string(root().join(readme)).unwrap();
        assert!(text.contains("](CONTRIBUTING.md"), "{readme}");
    }
}

#[test]
fn an_issue_without_a_form_stays_possible_for_the_report_of_usta() {
    let config = root().join(".github/ISSUE_TEMPLATE/config.yml");
    let config = fs::read_to_string(config).unwrap();
    assert!(
        config
            .lines()
            .any(|line| line == "blank_issues_enabled: true"),
        "Report a Problem opens issues/new with a title and a body"
    );
}
