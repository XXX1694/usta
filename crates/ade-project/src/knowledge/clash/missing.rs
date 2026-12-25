use std::collections::HashSet;
use std::path::Path;

use super::super::imports::{imports, leads_to};
use super::super::lines::code_in;
use super::text::{Said, Text, has};
use super::{About, Clash, Ground, Spot};

const LONGEST_KIND: usize = 5;
const NOT_A_PATH: [char; 14] = [
    '*', '<', '>', '{', '}', '$', ' ', '(', ')', '|', '=', '"', '\'', ',',
];
const OF_OTHERS: [&str; 6] = [
    "repo",
    "repos",
    "upstream",
    "installed",
    "репозитор",
    "установлен",
];
const KINDS_BROUGHT: [&str; 8] = ["md", "mdx", "txt", "json", "yml", "yaml", "toml", "rst"];
const MAY_BE_ABSENT: [&str; 40] = [
    "creat",
    "add ",
    "new ",
    "exampl",
    "e.g",
    "eg.",
    "i.e",
    "such as",
    "for instance",
    "like ",
    "generat",
    "writ",
    "output",
    "produc",
    "appear",
    "sav",
    "store",
    "stored",
    "remov",
    "delet",
    "renam",
    "mov",
    "former",
    "legacy",
    "old ",
    "no longer",
    "if ",
    "optional",
    "would",
    "might",
    "созда",
    "добав",
    "нов",
    "наприм",
    "пример",
    "генерир",
    "появ",
    "удал",
    "если",
    "запис",
];

pub fn missing(texts: &[Text], ground: &Ground) -> Vec<Clash> {
    let there = There::of(ground.tree);
    let folders: HashSet<&str> = ground
        .tree
        .iter()
        .filter_map(|file| Some(file.split_once('/')?.0))
        .collect();
    let mut found = Vec::new();
    for text in texts {
        found.extend(not_brought(text, &there, ground));
        if !text.is_of_the_project() || ground.tree.is_empty() {
            continue;
        }
        let beside = text
            .source
            .file
            .as_deref()
            .and_then(Path::parent)
            .unwrap_or(&ground.places.root);
        let mut met = HashSet::new();
        for said in text.said.iter().filter(|said| !said.is_code) {
            for path in own_code(said.text).into_iter().filter_map(a_path) {
                let first = path.split('/').next().unwrap_or_default();
                if !folders.contains(first) || met.contains(path) || there.has(path) {
                    continue;
                }
                let is_there = ground.places.root.join(path).exists() || beside.join(path).exists();
                let is_known =
                    is_there || may_be_absent(said) || is_about_others(text, said, &folders);
                if !is_known && met.insert(path) {
                    found.push(gone(text, said.number, said.text, path));
                }
            }
        }
    }
    let asked: Vec<String> = found.iter().filter_map(path_of).collect();
    if asked.is_empty() {
        return found;
    }
    let ignored = (ground.ignored)(&asked);
    found.retain(|clash| path_of(clash).is_none_or(|path| !ignored.contains(&path)));
    found
}

fn is_about_others(text: &Text, said: &Said, folders: &HashSet<&str>) -> bool {
    let mut beside = text.said.iter().filter(|other| other.part == said.part);
    beside.any(|other| {
        let mut code = other.code.iter();
        other.has(&OF_OTHERS) || code.any(|code| is_another_repository(code, folders))
    })
}

fn is_another_repository(code: &str, folders: &HashSet<&str>) -> bool {
    let is_a_name = |part: &str| {
        let mut letters = part.chars();
        letters.next().is_some_and(char::is_alphanumeric)
            && letters.all(|letter| letter.is_alphanumeric() || "-_".contains(letter))
    };
    let named = code.split_once('/');
    named.is_some_and(|(owner, name)| {
        is_a_name(owner) && is_a_name(name) && !folders.contains(owner)
    })
}

fn own_code(line: &str) -> Vec<&str> {
    let is_of_another = |at: usize| {
        let before = line[..at].trim_end();
        before.ends_with("'s") || before.ends_with("’s")
    };
    code_in(line)
        .into_iter()
        .filter(|(at, _)| !is_of_another(*at))
        .map(|(_, code)| code)
        .collect()
}

struct There {
    files: Vec<String>,
    whole: HashSet<String>,
    names: HashSet<String>,
}

impl There {
    fn of(tree: &[String]) -> Self {
        let files: Vec<String> = tree.iter().map(|file| file.to_lowercase()).collect();
        let name = |file: &String| file.rsplit('/').next().unwrap_or(file).to_owned();
        let names = files.iter().map(name).collect();
        let whole = files.iter().cloned().collect();
        Self {
            files,
            whole,
            names,
        }
    }

    fn has(&self, path: &str) -> bool {
        let path = path.trim_start_matches("./").to_lowercase();
        if self.whole.contains(&path) {
            return true;
        }
        let name = path.rsplit('/').next().unwrap_or(&path);
        self.names.contains(name)
            && self.files.iter().any(|file| {
                let before = file.strip_suffix(path.as_str());
                before.is_some_and(|before| before.is_empty() || before.ends_with('/'))
            })
    }
}

fn may_be_absent(said: &Said) -> bool {
    said.has(&MAY_BE_ABSENT) || has(said.heading, &MAY_BE_ABSENT)
}

fn path_of(clash: &Clash) -> Option<String> {
    match &clash.about {
        About::NoFile { path } if !path.starts_with(['/', '~']) && !path.contains("..") => {
            Some(path.clone())
        }
        _ => None,
    }
}

fn gone(text: &Text, line: usize, said: &str, path: &str) -> Clash {
    Clash {
        about: About::NoFile {
            path: path.to_owned(),
        },
        spots: vec![Spot::of(text.source, line, said)],
    }
}

fn a_path(code: &str) -> Option<&str> {
    let path = code.strip_prefix("./").unwrap_or(code);
    let path = match path.split_once(':') {
        Some((path, line))
            if line
                .chars()
                .all(|letter| letter.is_ascii_digit() || letter == '-') =>
        {
            path
        }
        Some(_) => return None,
        None => path,
    };
    let is_plain = !path.contains(NOT_A_PATH)
        && !path.contains("//")
        && !path.contains("..")
        && !path.starts_with(['/', '~', '-', '@', '#'])
        && path.is_ascii();
    let name = path.rsplit('/').next().filter(|name| *name != path)?;
    let (stem, kind) = name.rsplit_once('.')?;
    let is_a_file = !stem.is_empty()
        && !stem.eq_ignore_ascii_case("x")
        && !stem.eq_ignore_ascii_case("foo")
        && (1..=LONGEST_KIND).contains(&kind.len())
        && kind.chars().all(|letter| letter.is_ascii_alphanumeric())
        && kind.chars().any(|letter| letter.is_ascii_alphabetic());
    (is_plain && is_a_file).then_some(path)
}

fn not_brought(text: &Text, there: &There, ground: &Ground) -> Vec<Clash> {
    let file = text.source.file.as_deref();
    let Some(file) = file.filter(|_| text.whole.contains('@')) else {
        return Vec::new();
    };
    let lines: Vec<&str> = text.whole.lines().collect();
    imports(text.whole)
        .into_iter()
        .filter_map(|import| {
            let path = import
                .path
                .trim_end_matches(['.', ',', ';', ':', ')', '!', '?']);
            let (_, kind) = path.rsplit('/').next()?.rsplit_once('.')?;
            let is_a_text = KINDS_BROUGHT.contains(&kind.to_lowercase().as_str());
            let target = leads_to(path, file, &ground.places.home);
            let inside = target.strip_prefix(&ground.places.root).ok();
            let is_there = target.exists()
                || inside.is_some_and(|inside| there.has(&inside.to_string_lossy()));
            let said = lines.get(import.line - 1).copied().unwrap_or_default();
            (is_a_text && !is_there && !has(said, &MAY_BE_ABSENT))
                .then(|| gone(text, import.line, said, path))
        })
        .collect()
}
