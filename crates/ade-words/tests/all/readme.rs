use std::fs;
use std::path::Path;

const PAGES: [(&str, &str); 3] = [
    ("README.md", "English"),
    ("README.ru.md", "Русский"),
    ("README.kk.md", "Қазақша"),
];

fn page(file: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::read_to_string(root.join(file)).unwrap_or_else(|error| panic!("{file}: {error}"))
}

fn between<'a>(text: &'a str, before: &str, after: char) -> Vec<&'a str> {
    let parts = text.split(before).skip(1);
    parts.filter_map(|part| part.split(after).next()).collect()
}

fn leads_to(text: &str) -> Vec<&str> {
    let mut all = between(text, "](", ')');
    all.extend(between(text, "href=\"", '"'));
    all.extend(between(text, "src=\"", '"'));
    all.retain(|link| !link.starts_with("README"));
    all.sort_unstable();
    all
}

fn headings(text: &str) -> Vec<usize> {
    let levels = text.lines().filter_map(|line| match line {
        _ if line.starts_with("<h2") => Some(2),
        _ if line.starts_with('#') => Some(line.chars().take_while(|sign| *sign == '#').count()),
        _ => None,
    });
    levels.collect()
}

fn points(text: &str) -> usize {
    text.lines().filter(|line| line.starts_with("- ")).count()
}

#[test]
fn the_three_pages_say_the_same_things() {
    let english = page(PAGES[0].0);
    assert!(headings(&english).len() >= 7);
    for (file, _) in &PAGES[1..] {
        let other = page(file);
        assert_eq!(headings(&other), headings(&english), "{file}: headings");
        assert_eq!(leads_to(&other), leads_to(&english), "{file}: links");
        assert_eq!(points(&other), points(&english), "{file}: points");
    }
}

#[test]
fn every_page_leads_to_the_other_two_and_not_to_itself() {
    for (own, own_name) in PAGES {
        let text = page(own);
        let first = text.lines().next().unwrap_or_default().to_owned();
        for (file, name) in PAGES {
            let link = format!("<a href=\"{file}\">{name}</a>");
            assert_eq!(first.contains(&link), file != own, "{own}: {name}");
        }
        assert!(first.contains(own_name), "{own}");
    }
}

#[test]
fn what_a_page_leads_to_is_there() {
    let text = page(PAGES[0].0);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for link in leads_to(&text) {
        if !link.starts_with("http") && !link.starts_with('#') {
            assert!(root.join(link).exists(), "{link}");
        }
    }
}
